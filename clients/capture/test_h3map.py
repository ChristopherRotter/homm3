"""Checks of h3map.py's and h3lod.py's parts that need no game, no Wine and no display (E24 M4
T6, the reviewer's R6-1, R6-4, R6-5, R6-7, R6-11, R6-12, R6-13): the staging's checks and
writes, `frames`' kept live parts, the engine's binaries, the kept texts' alphabet. From
clients/capture/: `python3 -m unittest test_h3map` (numpy, as the harness)."""

import codecs
import contextlib
import io
import json
import os
import re
import struct
import tempfile
import time
import tomllib
import unittest
from pathlib import Path
from unittest import mock

import h3adv
import h3drive
import h3hillfort
import h3overview
import h3lod
import h3map
import h3mem
import h3start
import h3world

CLIENTS = Path(__file__).resolve().parents[1]


class ShippedBonus(unittest.TestCase):
    """R6-1: a shipped map's (and an underground's) `bonus = "gold"` is set before Begin, as a
    writer's map's is, not dropped."""

    def calls(self, **kwargs):
        calls = []
        game = mock.Mock(proc=None)
        game.wait.side_effect = lambda name, *_: calls.append(("wait", name))
        game.click.side_effect = lambda x, y, *_: calls.append(("click", x, y))
        game.matches.return_value = True
        with mock.patch.object(h3drive, "gold_bonus",
                               side_effect=lambda g, players: calls.append(("gold", players))), \
                mock.patch.object(h3map.h3adv, "dismiss"):
            h3map.to_shipped(game, **kwargs)
        return calls

    def test_the_gold_bonus_is_set_between_the_list_and_begin(self):
        calls = self.calls(gold=3)
        at = calls.index(("wait", "scenario_list"))
        self.assertEqual(calls[at + 1:at + 3], [("gold", 3), ("click", 497, 553)])

    def test_no_bonus_without_gold(self):
        self.assertNotIn("gold", [c[0] for c in self.calls()])

    def test_started_hands_the_gold_to_a_shipped_start(self):
        with tempfile.TemporaryDirectory() as tmp, \
                mock.patch.object(h3drive, "Game"), \
                mock.patch.object(h3map, "to_shipped") as shipped:
            h3map.started(Path(tmp) / "map.h3m", Path(tmp), shipped=True, gold=2)
        self.assertEqual(shipped.call_args.kwargs, {"gold": 2})


class CheckSituation(unittest.TestCase):
    """R6-1, R6-4, R6-5, R6-13: what `check_situation` refuses before the game starts."""

    SHIPPED = {"map": "A.h3m", "view": [0, 0, 0], "explored": "start"}

    def refused(self, sit, sequence=False):
        with self.assertRaises(ValueError) as err:
            h3map.check_situation("s.toml", sit, sequence=sequence)
        return str(err.exception)

    def test_a_shipped_bonus_needs_its_players(self):
        self.assertIn("players", self.refused({**self.SHIPPED, "bonus": "gold"}))
        self.assertIn("players", self.refused({**self.SHIPPED, "bonus": "gold", "players": 0}))
        self.assertIn("bonus", self.refused({**self.SHIPPED, "bonus": "random", "players": 2}))
        self.assertIn("without `bonus`", self.refused({**self.SHIPPED, "players": 2}))
        h3map.check_situation("s.toml", {**self.SHIPPED, "bonus": "gold", "players": 3})

    def test_reselect_needs_a_select(self):
        self.assertIn("reselect", self.refused({**self.SHIPPED, "reselect": [1, 2]}))
        h3map.check_situation("s.toml", {**self.SHIPPED, "select": {"town": [3, 4]},
                                         "reselect": [1, 2]})

    def test_diplomacy_twice_is_refused(self):
        hero = {"at": [1, 2], "diplomacy": 2, "secondary": [[4, 1]]}
        self.assertIn("Diplomacy", self.refused({"view": [0, 0, 0], "heroes": [hero]}))
        hero["secondary"] = [[7, 1]]
        h3map.check_situation("s.toml", {"view": [0, 0, 0], "heroes": [hero]})

    def test_a_sequence_s_situation_has_no_pointer(self):
        sit = {**self.SHIPPED, "pointer": [216, 472]}
        self.assertIn("pointer", self.refused(sit, sequence=True))
        h3map.check_situation("s.toml", sit)

    def test_a_sequence_refuses_one_before_the_game_starts(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "p.toml").write_text('map = "A.h3m"\nview = [0, 0, 0]\n'
                                              'pointer = [216, 472]\n')
            with mock.patch.object(h3map, "SITUATIONS", Path(tmp)), \
                    mock.patch.object(h3map.subprocess, "run"), \
                    mock.patch.object(h3map, "started") as started, \
                    self.assertRaisesRegex(ValueError, "pointer"):
                h3map.sequence({"id": "p", "situation": "p", "ms": 10}, Path(tmp) / "out")
        started.assert_not_called()

    def test_every_committed_situation_passes(self):
        for path in sorted((CLIENTS / "map/situations").glob("*.toml")):
            if path.name != "set.toml":
                h3map.check_situation(path, tomllib.loads(path.read_text()))
        for e in tomllib.loads((CLIENTS / "map/sequences.toml").read_text())["sequence"]:
            path = CLIENTS / "map/situations" / f"{e['situation']}.toml"
            h3map.check_situation(path, tomllib.loads(path.read_text()), sequence=True)


class FakeMem(h3mem.Mem):
    """A game's memory as bytes by address, one hero of Red's on every tile."""

    def __init__(self):
        self.bytes = {}

    def game(self):
        return 0

    def write_bytes(self, address, data):
        self.bytes.update(zip(range(address, address + len(data)), data))

    def hero_on(self, x, y, z=0):
        return 0

    def hero(self, index):
        return {"index": index, "name": "hero"}


class MarketSet(unittest.TestCase):
    """E24 M6 T6d1 (docs/epics/E24-design-m6.md §6.37): the Trading Post's recordings' list, the
    treasuries ours prints and a closing recording's comparison by Red's treasury and each
    colour's change."""

    def test_the_set_holds_its_recordings_and_refuses_an_unknown_input(self):
        entries = h3map.market_entries()
        # T6d1's 47 (five closing), T6d2's guild's 38 (six closing), T6d3a's Black Market's 28
        # (five closing), T6d3b's town's screen 3 47 (five closing, two with the OK box), T6h's
        # purchase that completes a combination 5 (two closing, one with its question).
        self.assertEqual(len(entries), 165)
        self.assertTrue(all(e.get("step") == "up" or e.get("town") == [20, 20]
                            for e in entries))
        self.assertEqual(sum(1 for e in entries if e.get("closed")), 23)
        self.assertEqual(sum(1 for e in entries if e["situation"] == "market-black"), 28)
        self.assertEqual(sum(1 for e in entries if e["situation"] == "market-merchants"), 47)
        self.assertEqual(sum(1 for e in entries if e.get("told")), 3)
        self.assertEqual(sum(1 for e in entries if e["situation"].startswith("market-lone")), 3)
        self.assertEqual(len(h3map.market_entries("transfer")), 1)
        for bad in ([{"id": "x", "situation": "s", "step": "up", "inputs": ["fly:1"]}],
                    [{"id": "x", "situation": "s", "step": "up", "pointer": "here"}],
                    [{"id": "x", "situation": "s", "step": "up", "town": [1, 2]}],
                    [{"id": "x", "situation": "s", "town": [1]}],
                    [{"id": "x", "situation": "s", "town": [1, 2], "inputs": ["key:up"]}],
                    [{"id": "x", "situation": "s", "town": [1, 2], "told": True,
                      "closed": True}]):
            with mock.patch.object(h3map.tomllib, "loads", return_value={"window": bad}):
                with self.assertRaises(ValueError):
                    h3map.market_entries()
        with self.assertRaises(SystemExit):
            h3map.market_entries("no such recording")

    def test_a_closing_recording_compares_red_and_each_change(self):
        lines = ["before 0 20 10 20 10 10 10 20000", "before 3 1 1 1 1 1 1 1",
                 "answer closed", "treasury 0 20 10 20 0 10 10 20000",
                 "treasury 3 1 1 1 11 1 1 1"]
        self.assertEqual(h3map.market_lines(lines, "before")[3], "1 1 1 1 1 1 1")
        before = {0: "20 10 20 10 10 10 20000", 3: "5 5 5 5 5 5 5"}
        after = {0: "20 10 20 0 10 10 20000", 3: "5 5 5 15 5 5 5"}
        entry = {"id": "x"}
        self.assertTrue(h3map.market_closed(entry, lines, before, after))
        after[3] = "5 5 5 14 5 5 5"
        self.assertFalse(h3map.market_closed(entry, lines, before, after))
        self.assertEqual(h3map.market_delta({0: "1 2"}, {0: "3 2"}), {0: [2, 0]})
        self.assertEqual(len(h3map.market_lines_digest(lines)), 16)

    def test_a_guild_s_closing_recording_compares_the_hero_s_army_too(self):
        """E24 M6 T6d2 (§6.38): ours' `army` line against the original's hero's slots."""
        lines = ["before 0 20 10 20 10 10 10 20000", "answer closed",
                 "treasury 0 20 10 20 10 10 10 20175", "army 72x10 - 70x20 - - - -"]
        self.assertEqual(h3map.market_lines(lines, "treasury")["army"],
                         "72x10 - 70x20 - - - -")
        self.assertNotIn("army", h3map.market_lines(lines, "before"))
        before = {0: "20 10 20 10 10 10 20000"}
        after = {0: "20 10 20 10 10 10 20175", "army": "72x10 - 70x20 - - - -"}
        entry = {"id": "x"}
        self.assertTrue(h3map.market_closed(entry, lines, before, after))
        self.assertEqual(h3map.market_delta(before, after), {0: [0, 0, 0, 0, 0, 0, 175]})
        after["army"] = "72x10 74x1 70x20 - - - -"
        self.assertFalse(h3map.market_closed(entry, lines, before, after))
        self.assertNotEqual(h3map.market_lines_digest(lines),
                            h3map.market_lines_digest(lines[:-1]))
        mem = mock.Mock()
        mem.hero.return_value = {"slots": [[72, 10], [-1, 0], [70, 20]] + [[-1, 0]] * 4}
        self.assertEqual(h3map.market_army(mem, 5), "72x10 - 70x20 - - - -")
        mem.hero.assert_called_with(5)

    def test_a_black_market_s_recording_writes_ours_stock_and_compares_the_artifacts(self):
        """E24 M6 T6d3a (§6.39): ours' `stock` line read for the original's record, its
        `artifacts` line against the original's hero's positions and backpack."""
        lines = ["before 0 20 10 20 10 10 10 20000", "stock 41 7 64 26 -1 27 99",
                 "answer closed", "treasury 0 20 10 20 10 10 10 15000", "artifacts 3,41 98"]
        self.assertEqual(h3map.market_stock(lines), [41, 7, 64, 26, -1, 27, 99])
        self.assertIsNone(h3map.market_stock(lines[:1] + ["stock 1 2"]))
        self.assertEqual(h3map.market_lines(lines, "treasury")["artifacts"], "3,41 98")
        before = {0: "20 10 20 10 10 10 20000"}
        after = {0: "20 10 20 10 10 10 15000", "artifacts": "3,41 98"}
        entry = {"id": "x"}
        self.assertTrue(h3map.market_closed(entry, lines, before, after))
        self.assertEqual(h3map.market_delta(before, after), {0: [0, 0, 0, 0, 0, 0, -5000]})
        after["artifacts"] = "3,41,98 -"
        self.assertFalse(h3map.market_closed(entry, lines, before, after))
        self.assertNotEqual(h3map.market_lines_digest(lines),
                            h3map.market_lines_digest(lines[:1] + lines[2:]))
        mem = mock.Mock()
        mem.hero.return_value = {"positions": {16: 3, 8: 41}, "backpack": [98]}
        self.assertEqual(h3map.market_artifacts(mem, 2), "3,41 98")
        mem.hero.return_value = {"positions": {}, "backpack": []}
        self.assertEqual(h3map.market_artifacts(mem, 2), "- -")


class UniversitySet(unittest.TestCase):
    """E24 M6 T6b (docs/epics/E24-design-m6.md §6.32): the University's recordings' list and
    the engine's four skills written into the original's University."""

    def test_the_set_reads_and_refuses_an_unknown_input(self):
        entries = h3map.university_entries()
        self.assertEqual(len(entries), 33)
        self.assertTrue(all(e["step"] == "up" for e in entries))
        bad = [{"id": "x", "situation": "s", "step": "up", "inputs": ["fly:1"]}]
        with mock.patch.object(h3map.tomllib, "loads", return_value={"dialog": bad}):
            with self.assertRaises(ValueError):
                h3map.university_entries()

    def test_the_skills_go_to_the_index_the_entrance_word_names(self):
        class Memory(FakeMem):
            def __init__(self):
                super().__init__()
                self.writes = []

            def object_at(self, x, y, z=0):
                return {"tile": [x - 1, y, z]}

            def game(self):
                return 0x1000

            def i32(self, address):
                return 36

            def u32(self, address):
                # The tile's word: index 2 in bits 13 to 24; the universities' array at 0x9000.
                return 0x9000 if address == 0x1000 + h3mem.UNIVERSITIES else 2 << 13

            def write_bytes(self, address, data):
                self.writes.append((address, data))

        mem = Memory()
        mem.write_university(11, 9, 0, skills=[26, 11, 10, 20])
        self.assertEqual(mem.writes,
                         [(0x9000 + 32, struct.pack("<4i", 26, 11, 10, 20))])


class HillFortSet(unittest.TestCase):
    """E24 M6 T6e (docs/epics/E24-design-m6.md §6.41): the Hill Fort's window's recordings' list,
    its inputs' points, the digests kept and the after-state compared."""

    def test_the_set_holds_forty_two_and_refuses_a_bad_entry(self):
        entries = h3hillfort.entries(h3map)
        self.assertEqual(len(entries), 42)
        self.assertEqual(sum(1 for e in entries if e.get("closed")), 6)
        good = {"id": "x", "situation": "s", "step": "up"}
        for wrong in ({"inputs": ["fly:1"]}, {"inputs": ["key:9"]}, {"inputs": ["release:ok"]},
                      {"step": "north"}, {"pointer": "gone"}, {"what": 1}):
            with mock.patch.object(h3hillfort.tomllib, "loads",
                                   return_value={"window": [{**good, **wrong}]}):
                with self.assertRaises(ValueError):
                    h3hillfort.entries(h3map)
        with self.assertRaises(SystemExit):
            h3hillfort.entries(h3map, "nowhere")

    def test_a_spot_is_an_item_a_slot_s_or_a_point(self):
        with mock.patch.object(h3hillfort.h3adv, "item_centre", side_effect=lambda _, i: i):
            for spot, item in (("ok", 0x7802), ("all", 204), ("row:3", 264), ("creature:6", 211)):
                self.assertEqual(h3hillfort.point(None, [74, 126], spot), item)
        self.assertEqual(h3hillfort.point(None, [74, 126], "20,-60"), (94, 66))

    def test_the_digests_are_kept_with_their_pointer_and_picture(self):
        kept = {"a": ("0123", [74, 126], None, None), "b": ("4567", [74, 126], [1, 2], [2, 0])}
        with tempfile.TemporaryDirectory() as folder:
            with mock.patch.object(h3hillfort, "FORT", Path(folder)):
                self.assertEqual(h3hillfort.kept_digests(), {})
                h3hillfort.write_digests(kept)
                self.assertEqual(h3hillfort.kept_digests(), kept)

    def test_the_after_state_is_the_army_and_the_treasury(self):
        lines = ["command x", "army hero 0:1:20 5:143:5", "treasury 20 10 20 10 10 8 17782"]
        mem = mock.Mock()
        mem.hero.return_value = {"slots": [(1, 20)] + [(-1, 0)] * 4 + [(143, 5), (-1, 0)]}
        mem.player.return_value = {"resources": dict(zip("abcdefg", (20, 10, 20, 10, 10, 8,
                                                                     17782)))}
        self.assertEqual(h3hillfort.after_of(mem, 0), h3hillfort.ours_after(lines))

    def test_the_rows_states_are_read_as_ours_writes_them(self):
        mem = mock.Mock()
        mem.hill_fort.return_value = {"rows": [{"creature": 0, "state": 1},
                                               {"creature": -1, "state": 7}], "whole": 2}
        self.assertEqual(h3hillfort.states(mem), "1 - 2")
        mem.hill_fort.return_value = None
        self.assertIsNone(h3hillfort.states(mem))


class OverviewSet(unittest.TestCase):
    """E24 L10 (docs/epics/E24-design-last.md §9.106): the Kingdom Overview's runs' list, their
    steps' items, what ours is given, the digests kept."""

    GOOD = {"id": "x", "situation": "s", "steps": ["hover:0:portrait", "shot:a"],
            "why": {"a": "?"}}

    def test_the_set_is_read_and_a_bad_run_refused(self):
        entries = h3overview.entries()
        self.assertEqual(len(entries), len({e["id"] for e in entries}))
        self.assertTrue(all(h3overview.shots_of(e) for e in entries))
        for wrong in ({"steps": ["fly:1", "shot:a"]}, {"steps": ["hover:0:portrait"]},
                      {"steps": ["hover:4:portrait", "shot:a"]}, {"steps": ["key:F1", "shot:a"]},
                      {"steps": ["shot:a", "shot:a"]}, {"why": {}}, {"open": "door"},
                      {"what": 1}):
            with mock.patch.object(h3overview.tomllib, "loads",
                                   return_value={"run": [{**self.GOOD, **wrong}]}):
                with self.assertRaises(ValueError):
                    h3overview.entries()
        with mock.patch.object(h3overview.tomllib, "loads",
                               return_value={"run": [self.GOOD, self.GOOD]}):
            with self.assertRaises(ValueError):
                h3overview.entries()
        with self.assertRaises(SystemExit):
            h3overview.entries("nowhere")

    def test_a_spot_names_the_executable_s_item(self):
        for spot, item in (("heroes", 195), ("flag:6", 46), ("0:portrait", 303),
                           ("3:sold:13", 832), ("ok", 0x7802), ("#1009", 1009), ("9:portrait", None),
                           ("0:nothing", None), ("5,7", None)):
            self.assertEqual(h3overview.item(spot), item, spot)
        self.assertEqual(h3overview.point(None, "5,7"), (5, 7))
        with mock.patch.object(h3overview.h3adv, "item_centre", side_effect=lambda _, i: i):
            self.assertEqual(h3overview.point(None, "1:town"), 404)

    def test_ours_takes_the_items_by_their_ids_and_the_parked_pointer(self):
        steps = ["click:0:misc", "press:5,7", "park", "release", "key:End", "reopen", "shot:a"]
        x, y = h3map.CREATURE_PARK
        park = f"hover:{x},{y}"
        self.assertEqual(h3overview.ours_steps(h3map, steps),
                         [park, "click:#329", "press:5,7", park, "release", "key:End", "reopen",
                          park, "shot:a"])

    def test_the_digests_are_kept_by_run_and_shot(self):
        kept = {"a/b": ("0123", [1, 2], None), "a/c": ("to-map", None, None),
                "a/d": ("4567", [1, 2], [[2, 0], [0, 3]])}
        with tempfile.TemporaryDirectory() as folder:
            with mock.patch.object(h3overview, "OVERVIEW", Path(folder)):
                self.assertEqual(h3overview.kept_digests(), {})
                h3overview.write_digests(kept)
                self.assertEqual(h3overview.kept_digests(), kept)
        self.assertEqual(h3overview.digest(h3map, None, ["told x", "answer town 1"], None),
                         "to-town-1")


class StartSet(unittest.TestCase):
    """E24 M6 T9 (docs/epics/E24-design-m6.md §6.48): the recordings of the combination a new
    game's artifact bonus completes: their list, the digests kept, what the hero wears."""

    def test_the_set_holds_four_and_refuses_a_bad_entry(self):
        entries = h3start.entries()
        self.assertEqual([e["id"] for e in entries], ["ask", "held", "yes", "no"])
        good = {"id": "x", "situation": "s"}
        for wrong in ({}, {"differing": 0, "answer": "yes"}, {"answer": "maybe"},
                      {"differing": 0, "what": 1}):
            with mock.patch.object(h3start.tomllib, "loads",
                                   return_value={"start": [{**good, **wrong}]}):
                with self.assertRaises(ValueError):
                    h3start.entries()
        with self.assertRaises(SystemExit):
            h3start.entries("nowhere")

    def test_the_digests_are_kept_by_id(self):
        with tempfile.TemporaryDirectory() as folder:
            with mock.patch.object(h3start, "START", Path(folder)):
                self.assertEqual(h3start.kept_digests(), {})
                h3start.write_digests({"a": "0123", "b": "4567"})
                self.assertEqual(h3start.kept_digests(), {"a": "0123", "b": "4567"})

    def test_what_is_worn_is_written_as_ours_writes_it(self):
        mem = mock.Mock()
        mem.hero.return_value = {"worn": {"ring": 131, "machine4": 3}}
        self.assertEqual(h3start.worn(mem, 0), "3,131")


class TavernSet(unittest.TestCase):
    """E24 M6 T6c1b (docs/epics/E24-design-m6.md §6.34): the tavern's recordings' list, the
    engine's offers read from ours and written into the original's, ours' shots and the cursor's
    masks."""

    def test_the_set_reads_and_refuses_a_bad_entry(self):
        entries = h3map.tavern_entries()
        self.assertEqual(len(entries), 14)
        self.assertTrue(all(e["step"] == "up" and e["shots"] for e in entries))
        for bad in ({"inputs": ["1:fly:recruit"]}, {"inputs": ["5:hover:recruit", "1:release"]},
                    {"inputs": ["1:release:x"]}, {"inputs": ["1:key:f1"]},
                    {"inputs": ["x:hover:recruit"]}, {"shots": [2, 1]}, {"missing": 2},
                    {"shots": []}, {"what": 1}):
            entry = {"id": "x", "situation": "s", "step": "up", "shots": [1], **bad}
            with mock.patch.object(h3map.tomllib, "loads", return_value={"dialog": [entry]}):
                with self.assertRaises(ValueError, msg=bad):
                    h3map.tavern_entries()

    def test_ours_offers_and_shots_are_read(self):
        lines = ["offer 0 95 54 20 0:70:40", "offer 1 none", "rumour None",
                 "shot 10", "box 202 48 395 504", "box 64 7 672 586", "status a\\nb",
                 "screen ", "frame 0", "selected 0", "answer cancel", "shot 20 closed"]
        self.assertEqual(h3map.tavern_offers(lines), [(95, 54, 20, [[0, 70, 40]]), None])
        self.assertEqual(h3map.tavern_shots(lines),
                         {10: ([[202, 48, 395, 504], [64, 7, 672, 586]], "a\nb"), 20: None})

    def test_the_offers_go_to_red_s_slots_and_records(self):
        class Memory(FakeMem):
            def __init__(self):
                super().__init__()
                self.calls = []

            def write_experience(self, index, experience):
                self.calls.append(("experience", index, experience))

            def write_mana(self, index, mana):
                self.calls.append(("mana", index, mana))

            def hero_record(self, index):
                return 0x100 * index

            def write_army(self, at, army):
                self.calls.append(("army", at, army))

        mem = Memory()
        h3map.tavern_write_offers(mem, [(3, 50, 10, [[1, 70, 4]]), (5, 60, 20, [])], 1)
        base = h3mem.PLAYERS + h3mem.PLAYER_OFFERS
        self.assertEqual(bytes(mem.bytes[base + i] for i in range(8)),
                         struct.pack("<2i", 3, -1))
        empty = [[-1, 0]] * 7
        self.assertEqual(mem.calls, [
            ("experience", 3, 50), ("mana", 3, 10),
            ("army", 0x300 + h3mem.ARMY, [[-1, 0], [70, 4]] + empty[2:]),
            ("experience", 5, 60), ("mana", 5, 20), ("army", 0x500 + h3mem.ARMY, empty)])

    def test_the_cursor_s_squares_are_every_point_visited(self):
        entry = {"inputs": ["10:hover:recruit", "20:click:offer:1", "30:hover:790,595",
                            "40:hover:recruit", "50:hover:12,34"]}
        self.assertEqual(h3map.tavern_pointers(entry, 5), [])
        self.assertEqual(h3map.tavern_pointers(entry, 45), [(522, 430), (393, 379)])
        self.assertEqual(h3map.tavern_pointers(entry, 60),
                         [(522, 430), (393, 379), (12, 34)])
        screen = h3map.np.ones((600, 800), dtype=h3map.np.uint16)
        masked = h3map.tavern_masked(screen, [(100, 100)])
        self.assertEqual(int((masked == 0).sum()), h3map.SPLIT_CURSOR ** 2)


class WorldSet(unittest.TestCase):
    """E24 M6 T6g (docs/epics/E24-design-m6.md §6.46): the view of the world's recordings' list,
    its inputs, and what a cast reveals."""

    def test_the_set_reads_and_refuses_a_bad_entry(self):
        entries = h3world.entries()
        self.assertEqual({(e["spell"], e["mastery"]) for e in entries if "spell" in e}
                         - {(s, m) for s in (3, 5) for m in (1, 2, 3)}, set())
        self.assertTrue(all((h3world.WORLD / f"{e['situation']}.toml").exists() for e in entries))
        self.assertEqual(h3world.entries("earth-1"), entries[:1])
        with self.assertRaises(SystemExit):
            h3world.entries("nothing")
        good = {"id": "x", "situation": "s"}
        for bad in ({"spell": 3}, {"spell": 4, "mastery": 1}, {"by": "flags"},
                    {"spell": 3, "mastery": 1, "by": "scroll"}, {"what": 1},
                    {"inputs": ["wave:x1"]}, {"inputs": ["release:x1"]}, {"inputs": ["key:f1"]}):
            with mock.patch.object(h3world.tomllib, "loads",
                                   return_value={"world": [{**good, **bad}]}):
                with self.assertRaises(ValueError, msg=bad):
                    h3world.entries()
        with mock.patch.object(h3world.tomllib, "loads", return_value={"world": [good, good]}):
            with self.assertRaises(ValueError):
                h3world.entries()

    def test_an_input_is_ours_point_or_scan_code(self):
        self.assertEqual([h3world.ours_input(i) for i in (
            "click:x4", "press:map:20,130", "move:5,6", "release", "key:enter", "keydown:p")],
            ["click:765,234", "press:650,156", "move:5,6", "release", "key:28", "keydown:25"])
        self.assertTrue(h3world.closes({"inputs": ["click:x1", "key:escape"]}))
        self.assertFalse(h3world.closes({"inputs": ["keydown:enter"]}) or h3world.closes({}))

    def test_what_a_cast_reveals(self):
        self.assertEqual([h3world.reveals(3, m) for m in (0, 1, 2, 3)], [
            {"piles"}, {"piles"}, {"piles", "mines"}, {"piles", "mines", "ground"}])
        self.assertEqual([h3world.reveals(5, m) for m in (1, 2, 3)], [
            {"artifacts"}, {"artifacts", "heroes"}, {"artifacts", "heroes", "towns"}])
        self.assertEqual(h3world.reveals(None, None), set())


class ShipyardDialog(unittest.TestCase):
    """E24 M6 T6a (docs/epics/E24-design-m6.md §6.31): a Shipyard's boat dialog over the map is
    no message box (the timeline draws it from the find's facts)."""

    class Memory(FakeMem):
        def __init__(self, vtable):
            super().__init__()
            self.vtable = vtable

        def dialog(self):
            return {"at": 0x100, "vtable": self.vtable, "box": [235, 106, 329, 388]}

        def manager_field(self, field):
            return 0

        def dialog_items(self):
            return []

        def dialog_pictures(self):
            return []

        def i32(self, address):
            return 0

    def test_the_boat_dialog_is_no_box(self):
        self.assertIsNone(self.Memory(h3mem.SHIPYARD_VTABLE).message_box())
        box = self.Memory(0x123456).message_box()
        self.assertEqual(box["box"], [235, 106, 329, 388])


class HeldTexts(unittest.TestCase):
    """E24 L3 (docs/epics/E24-design-last.md §9.30, §9.34): a right press's text as its popup's
    table tells it, and a message box's pictures' hidden frames."""

    def test_a_picture_s_text_tells_its_type(self):
        self.assertEqual(h3map.held_text_toml("any", False, [8, 7]), "picture = [8, 7]\n")

    def test_a_box_s_frames(self):
        class Memory(ShipyardDialog.Memory):
            def dialog_items(self):
                return [{"at": 0x200, "id": 0x7809, "vtable": h3mem.CHOICE_VTABLE, "text": None,
                         "box": [295, 332, 86, 97], "state": 2}]

            def i32(self, address):
                return {0x238: 17, 0x23C: 500}.get(address, 0)

        box = Memory(0x123456).message_box()
        self.assertEqual(box["frames"], [[[295, 332, 86, 97], 17, 500]])


class TownStills(unittest.TestCase):
    """E24 M7 T1b1 (docs/epics/E24-design-m7.md §7.12): the town screen's reads, its stills'
    digest and their list and situations."""

    class Memory(FakeMem):
        def read(self, address, size):
            return bytes(self.bytes.get(a, 0) for a in range(address, address + size))

    def test_a_piece_s_fields(self):
        raw = struct.pack("<4i8xii", 12, 3, 304, 92, 1, 30)
        self.assertEqual(h3mem.town_piece_fields(raw), [30, 1, 12, 3, 304, 92])

    def test_the_town_screen_as_its_manager_holds_it(self):
        mem = self.Memory()
        self.assertIsNone(mem.town_screen())
        manager, dialog, piece, towns = 0x100000, 0x200000, 0x300000, 0x400000
        mem.write_bytes(h3mem.TOWN_MANAGER, struct.pack("<I", manager))
        mem.write_bytes(manager + h3mem.TOWN_DIALOG, struct.pack("<I", dialog))
        mem.write_bytes(manager + h3mem.TOWN_PIECE_COUNT, struct.pack("<i", 1))
        mem.write_bytes(manager + h3mem.TOWN_PIECES, struct.pack("<I", piece))
        mem.write_bytes(manager + h3mem.TOWN_PIECES_FACTION, struct.pack("<i", 5))
        mem.write_bytes(manager + h3mem.TOWN_SPLIT, struct.pack("<i", 0))
        mem.write_bytes(piece, struct.pack("<4i8xii", 20, 19, 0, 0, 1, 21))
        mem.write_bytes(dialog + h3mem.TOWN_LIST_TOP, struct.pack("<i", 2))
        mem.write_bytes(dialog + h3mem.TOWN_CELLS, struct.pack("<8i", 0, 8, *[-1] * 6))
        mem.write_bytes(h3mem.TOWN_HOVERED, struct.pack("<i", -1))
        mem.write_bytes(h3mem.TOWN_LIST_PLACE, struct.pack("<i", 3))
        # The manager's town the first of the game's towns.
        mem.write_bytes(manager + h3mem.TOWN_MANAGER_TOWN, struct.pack("<I", towns))
        mem.write_bytes(h3mem.TOWNS, struct.pack("<II", towns, towns + h3mem.TOWN_SIZE))
        self.assertEqual(mem.town_screen(), {
            "town": 0, "faction": 5, "pieces": [[21, 1, 20, 19, 0, 0]], "hovered": -1,
            "place": 3, "top": 2, "cells": [0, 8, -1, -1, -1, -1, -1, -1], "split": 0})
        mem.write_bytes(manager + h3mem.TOWN_PIECE_COUNT, struct.pack("<i", 45))
        with self.assertRaises(RuntimeError):
            mem.town_screen()

    def test_an_army_by_slot(self):
        mem = self.Memory()
        mem.write_bytes(0x500, struct.pack("<7i7i", 1, -1, 3, -1, -1, -1, -1,
                                           10, 0, 5, 0, 0, 0, 0))
        self.assertEqual(mem.army_slots(0x500)[:3], [[1, 10], [-1, 0], [3, 5]])

    def test_the_digest_is_the_screen_s(self):
        cap = h3map.np.zeros((600, 800), h3map.np.uint16)
        first = h3map.town_digest(cap)
        self.assertEqual(len(first), 16)
        self.assertEqual(h3map.town_digest(cap.copy()), first)
        cap[599, 799] = 1
        self.assertNotEqual(h3map.town_digest(cap), first)

    def test_the_view_s_digest_leaves_the_panel_out(self):
        # E24 M7 T2a: the panel's rows (374 on) set to 0, the screen itself left as it was.
        cap = h3map.np.zeros((600, 800), h3map.np.uint16)
        cap[374:, :] = 7
        view = h3map.town_view_digest(cap)
        self.assertEqual(view, h3map.town_digest(h3map.np.zeros((600, 800), h3map.np.uint16)))
        self.assertEqual(int(cap[599, 799]), 7)
        cap[373, 0] = 1
        self.assertNotEqual(h3map.town_view_digest(cap), view)

    def test_every_still_s_situation_passes_its_checks(self):
        stills = tomllib.loads((h3map.TOWN / "set.toml").read_text())["still"]
        self.assertEqual(len({e["id"] for e in stills}), len(stills))
        for e in stills:
            path = h3map.TOWN_SITUATIONS / f"{e['situation']}.toml"
            sit = tomllib.loads(path.read_text())
            h3map.check_situation(path, sit)
            towns = {tuple(t["at"]): t for t in sit["towns"]}
            self.assertEqual(towns[tuple(e["town"])].get("owner"), 0, e["id"])


class HallStills(unittest.TestCase):
    """E24 M7 T4b1 (docs/epics/E24-design-m7.md §7.26): the hall's stills' entries, their items
    and labels, without the game."""

    def test_every_hall_still_passes_its_checks(self):
        stills = tomllib.loads(h3map.HALL_SET.read_text())["still"]
        self.assertEqual(len({e["id"] for e in stills}), len(stills))
        for e in stills:
            h3map.check_hall_entry(e)
            path = h3map.TOWN_SITUATIONS / f"{e['situation']}.toml"
            sit = tomllib.loads(path.read_text())
            h3map.check_situation(path, sit)
            towns = {tuple(t["at"]): t for t in sit["towns"]}
            self.assertEqual(towns[tuple(e["town"])].get("owner"), 0, e["id"])

    def test_a_hall_still_s_mistakes_are_refused(self):
        base = {"id": "h", "situation": "castle-hall", "town": [20, 20]}
        for wrong in ({"hover": []}, {"right": True}, {"dialog_hovers": [[1, 1]]},
                      {"slot": 5, "right": True, "pointer": [1, 1]},
                      {"hovers": [[800, 10]]}):
            with self.assertRaises(ValueError, msg=wrong):
                h3map.check_hall_entry({**base, **wrong})
        h3map.check_hall_entry({**base, "slot": 5, "dialog_hovers": [[279, 501]]})

    def test_the_items_keep_a_def_s_frame_and_label_a_text(self):
        items = [{"id": 700, "vtable": h3mem.PICTURE_VTABLE, "frame": 11, "text": None,
                  "state": 6, "box": [34, 37, 150, 70]},
                 {"id": 0x7800, "vtable": 0x63BB54, "frame": 0, "text": None, "state": 6,
                  "box": [748, 556, 48, 40]},
                 {"id": 502, "vtable": h3mem.TEXT_VTABLE, "frame": 1234, "text": "Exit Hall",
                  "state": 6, "box": [3, 555, 741, 18]}]
        self.assertEqual(h3map.hall_items(items, ()),
                         [[700, 6, 11, "", 34, 37, 150, 70], [0x7800, 6, 0, "", 748, 556, 48, 40],
                          [502, 6, -1, "[HALLINFO:8]", 3, 555, 741, 18]])

    def test_a_sequence_keeps_the_hall_s_items_but_the_shared_ids(self):
        # E24 M7 T4b2: over the town screen, the hall's and the build dialog's items by id.
        items = [{"id": 2, "vtable": h3mem.PICTURE_VTABLE, "frame": 5, "text": None, "state": 6},
                 {"id": 65535, "vtable": h3mem.TEXT_VTABLE, "frame": 0, "text": "500",
                  "state": 6},
                 {"id": 65535, "vtable": h3mem.PICTURE_VTABLE, "frame": 6, "text": None,
                  "state": 6},
                 {"id": 7, "vtable": h3mem.TEXT_VTABLE, "frame": 9, "text": "Build Tavern",
                  "state": 6},
                 {"id": 5, "vtable": h3mem.TEXT_VTABLE, "frame": 9, "text": "Requires:\nFort",
                  "state": 6}]
        self.assertEqual(h3map.hall_over_items(items, ()),
                         {2: [6, 5, ""], 7: [6, -1, "[GENRLTXT:596]"],
                          5: [6, -1, "[GENRLTXT:53] [BLDGNEUT:7]"]})

    def test_the_hall_s_labels_leave_the_others_as_they_were(self):
        self.assertEqual(h3map.hall_label("Cannot afford Capitol"), "[HALLINFO:6]")
        self.assertEqual(h3map.hall_label("Requires:\nTavern,  Blacksmith"),
                         "[GENRLTXT:53]\n[OBJNAMES:95],  [BLDGNEUT:16]")
        self.assertEqual(h3lod.label("Exit Hall"), "[GENRLTXT:601] [GENRLTXT:593]")


class ThievesStills(unittest.TestCase):
    """E24 M7 T6b2 (docs/epics/E24-design-m7.md §7.42): the Thieves' Guild's stills' entries and
    labels, and its own screen kind, without the game."""

    def test_every_thieves_still_passes_its_checks(self):
        stills = tomllib.loads(h3map.THIEVES_SET.read_text())["still"]
        self.assertEqual(len({e["id"] for e in stills}), len(stills))
        for e in stills:
            h3map.check_thieves_entry(e)
            situation = h3map.TOWN_SITUATIONS / f"{e['situation']}.toml"
            sit = tomllib.loads(situation.read_text())
            h3map.check_situation(situation, sit)
            # The computers' tactics are the new game's draws: every still has its seed.
            self.assertIn("seed", e, e["id"])
            red = [h for h in sit["heroes"] if h.get("owner", 0) == 0]
            if e["opens"] in ("den", "map-tavern"):
                self.assertEqual(len(red), 1, e["id"])
                x, y = red[0]["at"]
                dx, dy = {"left": (-1, 0), "right": (1, 0), "up": (0, -1),
                          "down": (0, 1)}[e["step"]]
            if e["opens"] == "den":
                dens = [o for o in sit["objects"] if o["def"].lower() == "avxdent.def"]
                self.assertEqual([d["at"] for d in dens], [[x + dx, y + dy]], e["id"])
            elif e["opens"] == "map-tavern":
                # E24 M6 T6c2b: the step onto a map Tavern's entrance (one left of its anchor);
                # Red's towns without a Tavern (an owned town's standard set has one), so the
                # window shows level 0.
                taverns = [o for o in sit["objects"] if o["def"].lower() == "avxtvrn0.def"]
                self.assertEqual([[t["at"][0] - 1, t["at"][1]] for t in taverns],
                                 [[x + dx, y + dy]], e["id"])
                for town in sit.get("towns", []):
                    if town.get("owner") == 0:
                        self.assertNotIn(town["buildings"], ("village", "fort"), e["id"])
                        self.assertNotIn(6, town.get("bits", []), e["id"])
            else:
                towns = {tuple(t["at"]): t for t in sit["towns"]}
                self.assertEqual(towns[tuple(e["town"])].get("owner"), 0, e["id"])

    def test_a_thieves_still_s_mistakes_are_refused(self):
        den = {"id": "t", "situation": "den-four", "opens": "den", "step": "left", "seed": 1}
        tavern = {"id": "t", "situation": "thieves-tavern-1", "opens": "tavern", "town": [6, 6]}
        mapped = {"id": "t", "situation": "thieves-map-tavern", "opens": "map-tavern",
                  "step": "up", "seed": 1}
        for wrong in ({"opens": "map"}, {"step": "nowhere"}, {"town": [6, 6]}, {"hover": []},
                      {"right": True}, {"press_opens": "hire"},
                      {"press": [1, 1], "press_opens": "hire"},
                      {"press": [300, 404], "right": True, "pointer": [1, 1]},
                      {"hovers": [[800, 10]]}, {"engine_seed": -1}, {"engine_seed": "1"},
                      {"drawn_rows": [9]}, {"drawn_rows": [True]}):
            with self.assertRaises(ValueError, msg=wrong):
                h3map.check_thieves_entry({**den, **wrong})
        h3map.check_thieves_entry({**den, "engine_seed": 811, "drawn_rows": [2]})
        with self.assertRaises(ValueError):
            h3map.check_thieves_entry({**tavern, "step": "left"})
        with self.assertRaises(ValueError):
            h3map.check_thieves_entry({k: v for k, v in tavern.items() if k != "town"})
        for wrong in ({"step": "nowhere"}, {"town": [6, 6]}):
            with self.assertRaises(ValueError, msg=wrong):
                h3map.check_thieves_entry({**mapped, **wrong})
        with self.assertRaises(ValueError):
            h3map.check_thieves_entry({k: v for k, v in mapped.items() if k != "step"})
        h3map.check_thieves_entry(mapped)
        h3map.check_thieves_entry({**den, "press": [300, 404], "right": True,
                                   "press_opens": "message"})
        h3map.check_thieves_entry(tavern)

    def test_the_thieves_guild_labels_its_texts(self):
        self.assertEqual(h3map.thieves_label("1st"), "[JKTEXT:16]")
        self.assertEqual(h3map.thieves_label("Best Monster"), "[JKTEXT:35]")
        self.assertEqual(h3map.thieves_label("Warrior"), "[ARRAYTXT:169]")
        self.assertEqual(h3map.thieves_label("12"), "12")

    def test_a_thieves_still_keeps_the_guild_as_toml_arrays(self):
        guild = {"columns": [0, 1], "rows": {"0": {"1": [4, 0], "0": [3]}},
                 "parts": [{"colour": 0, "hero": 0, "skills": ["3", "2", "1", "1"],
                            "tactic": "GENRLTXT:500", "creature": 13}, {"colour": 1}]}
        text = "".join(f"{key} = {value}\n"
                       for key, value in h3map.thieves_guild_parts(guild).items())
        self.assertEqual(tomllib.loads(text), {
            "columns": [0, 1], "rows": [[0, 0, [3]], [0, 1, [4, 0]]],
            "parts": [[0, 0, [3, 2, 1, 1], "GENRLTXT:500", 13], [1, -1, [], "", -1]]})

    def test_the_thieves_guild_has_its_own_kind(self):
        # The Mage Guild's window keeps `guild` (E24 M7 T5b), the Thieves' Guild's is `thieves`.
        self.assertEqual(h3adv.SCREEN_KINDS[0x6437DC], "guild")
        self.assertEqual(h3adv.SCREEN_KINDS[h3adv.THIEVES_VTABLE], "thieves")
        self.assertEqual(h3adv.THIEVES_VTABLE, 0x643764)
        self.assertIn(("thieves", "close"), h3adv.CLOSE_AFTER)

class WindowStills(unittest.TestCase):
    """E24 M7 T5b (docs/epics/E24-design-m7.md §7.32): the fort's and the guild's stills' entries,
    their items and labels, without the game."""

    def test_every_window_still_passes_its_checks(self):
        for kind, path in (("fort", h3map.FORT_SET), ("guild", h3map.GUILD_SET)):
            stills = tomllib.loads(path.read_text())["still"]
            self.assertEqual(len({e["id"] for e in stills}), len(stills))
            for e in stills:
                h3map.check_window_entry(e, kind)
                situation = h3map.TOWN_SITUATIONS / f"{e['situation']}.toml"
                sit = tomllib.loads(situation.read_text())
                h3map.check_situation(situation, sit)
                towns = {tuple(t["at"]): t for t in sit["towns"]}
                self.assertEqual(towns[tuple(e["town"])].get("owner"), 0, e["id"])
                # The guild's spells are the start's draw: every guild still has its seed.
                self.assertTrue(kind == "fort" or "seed" in e, e["id"])

    def test_a_window_still_s_mistakes_are_refused(self):
        base = {"id": "w", "situation": "castle-mixed", "town": [20, 20]}
        for wrong in ({"hover": []}, {"right": True}, {"press_opens": "hire"},
                      {"press": [100, 60], "right": True, "pointer": [1, 1]},
                      {"opens": "hire"}, {"opens": "message", "hovers": [[1, 1]]},
                      {"hovers": [[800, 10]]}):
            with self.assertRaises(ValueError, msg=wrong):
                h3map.check_window_entry({**base, **wrong}, "fort")
        h3map.check_window_entry({**base, "press": [100, 60], "right": True}, "fort")
        h3map.check_window_entry({**base, "opens": "message", "seed": 1}, "guild")

    def test_the_windows_label_their_texts(self):
        self.assertEqual(h3map.window_label("Available:  14"), "[GENRLTXT:218]  14")
        self.assertEqual(h3map.window_label("Damage per Attack"), "[CASTINFO:2]")
        self.assertEqual(h3map.window_label("Exit Citadel"), "[CASTINFO:6]")
        self.assertEqual(h3map.window_label("The Aurora Borealias makes all spells available."),
                         "[GENRLTXT:715]")
        description = h3lod.table("SPTRAITS.TXT")[5][29].strip('"')
        self.assertEqual(h3map.window_label(description).strip(), "[SPTRAITS:5.29]")
        # The hall's and the common labels as they were.
        self.assertNotIn("CASTINFO", h3map.hall_label("Damage per Attack"))
        self.assertEqual(h3lod.label("Exit Hall"), "[GENRLTXT:601] [GENRLTXT:593]")

    def test_a_sequence_keeps_a_window_s_items_but_the_shared_ids(self):
        items = [{"id": 1, "vtable": h3mem.PICTURE_VTABLE, "frame": 37, "text": None, "state": 6},
                 {"id": 65535, "vtable": h3mem.PICTURE_VTABLE, "frame": 3, "text": None,
                  "state": 6},
                 {"id": 65535, "vtable": h3mem.PICTURE_VTABLE, "frame": 4, "text": None,
                  "state": 6},
                 {"id": 138, "vtable": h3mem.TEXT_VTABLE, "frame": 0, "text": "Attack Skill",
                  "state": 6}]
        self.assertEqual(h3map.window_over_items(items, ()),
                         {1: [6, 37, ""], 138: [6, -1, "[PRISKILL:0]"]})


class ServiceWindows(unittest.TestCase):
    """E24 M7 T6a2 (docs/epics/E24-design-m7.md §7.37, §7.38): the Blacksmith's and the
    Transformer's dialogs over the town screen, their kinds, items and labels, without the game."""

    def test_their_vtables_name_their_kinds(self):
        self.assertEqual(h3adv.SCREEN_KINDS[h3adv.SMITH_VTABLE], "smith")
        self.assertEqual(h3adv.SCREEN_KINDS[h3adv.TRANSFORMER_VTABLE], "transformer")

    def test_the_services_label_their_texts(self):
        self.assertEqual(h3lod.label("Ballista purchased", hall="services"), "[TCOMMAND:31]")
        self.assertEqual(h3lod.label("Place all creatures in the transformer", hall="services"),
                         "[HELP:590]")
        self.assertEqual(h3lod.label("Only visiting heroes may use the Blacksmith.",
                                     hall="services"), "[GENRLTXT:274]")
        # The windows' and the common labels as they were.
        self.assertNotIn("TCOMMAND", h3map.window_label("Ballista purchased"))
        self.assertEqual(h3lod.label("Exit Hall"), "[GENRLTXT:601] [GENRLTXT:593]")

    def test_a_sequence_keeps_their_slots_and_buttons_frames(self):
        items = [{"id": 102, "vtable": 0x64165C, "frame": 60, "text": None, "state": 6},
                 {"id": 144, "vtable": 0x63BBBC, "frame": 0, "text": None, "state": 38},
                 {"id": 146, "vtable": h3mem.TEXT_VTABLE, "frame": 0,
                  "text": "The Walking Dead will become Skeletons", "state": 6},
                 {"id": 65535, "vtable": h3mem.TEXT_VTABLE, "frame": 0, "text": "1",
                  "state": 6},
                 {"id": 65535, "vtable": h3mem.TEXT_VTABLE, "frame": 0, "text": "2",
                  "state": 6}]
        self.assertEqual(h3map.service_over_items(items, ()),
                         {102: [6, 60, ""], 144: [38, 0, ""], 146: [6, -1, "[GENRLTXT:490]"]})


class HeroScreenOverTheTown(unittest.TestCase):
    """E24 M7 T6d2 (docs/epics/E24-design-m7.md §7.51): the hero screen's items over the town
    screen keep a frame only for a picture or a button (its ids share the town dialog's)."""

    def test_a_text_sharing_a_town_def_id_has_no_frame(self):
        items = [{"id": 116, "vtable": h3mem.PICTURE_VTABLE, "frame": 4, "text": None, "state": 6},
                 {"id": 103, "vtable": h3mem.TEXT_VTABLE, "frame": 71321041, "text": "12",
                  "state": 6},
                 {"id": 30720, "vtable": 0x63BB54, "frame": 0, "text": None, "state": 6}]
        self.assertEqual(h3map.hero_over_items(items, ()),
                         {116: [6, 4, ""], 103: [6, -1, "12"], 30720: [6, 0, ""]})
        # The town dialog's own reading takes the frame by the id.
        self.assertEqual(h3map.town_items(items, ())[103], [6, 71321041, "12"])


class TownSequences(unittest.TestCase):
    """E24 M7 T1b2a (docs/epics/E24-design-m7.md §7.13): a town sequence's checks, its timeline's
    lines and the screen's changed box, without the game."""

    BASE = {"id": "s", "situation": "castle-all", "town": [20, 20], "ms": 100}

    def test_a_live_part_follows_the_town_and_its_heroes(self):
        # E24 M7 T2c3: the shown town, its garrison hero and visitor, the armies.
        class Mem:
            def __init__(self, visitor):
                self.visitor = visitor

            def screen_town(self):
                return 2

            def town_record(self, index):
                return {"garrison_hero": 5, "visiting_hero": self.visitor, "army": [[0, 1]]}

            def hero_record(self, hero):
                return 0x1000 * (hero + 1)

            def army_slots(self, at):
                return [[at // 0x1000, 1]]

        key = h3map.town_facts_key(Mem(7))
        self.assertEqual(key, (2, 5, 7, [[0, 1]], [[6, 1]], [[8, 1]]))
        self.assertNotEqual(h3map.town_facts_key(Mem(-1)), key)
        self.assertEqual(h3map.town_facts_key(Mem(-1))[5], [])

    def inputs(self, *items, **more):
        return h3map.town_sequence_inputs({**self.BASE, **more, "inputs": list(items)})

    def test_the_merchants_stock_written_is_the_engine_s(self):
        # E24 M7 T6e3: the engine's seven by ours' `market --town`, written into the game's.
        class Mem:
            stock = None

            def write_stock(self, artifacts):
                self.stock = artifacts

        path, out = h3map.TOWN_SITUATIONS / "dungeon-market.toml", Path("/tmp")
        asked = []

        def said(line):
            def run(*args):
                asked.append(args)
                return f"before 0 20 10\n{line}\nscreen 0\n"
            return run

        mem = Mem()
        with mock.patch.object(h3map, "run", said("stock 1 2 3 4 5 6 -1")):
            h3map.town_merchants_stock(mem, path, [20, 20], out)
        self.assertEqual(mem.stock, [1, 2, 3, 4, 5, 6, -1])
        self.assertIn("20,20", asked[0])
        with mock.patch.object(h3map, "run", said("answer closed")), \
                self.assertRaises(RuntimeError):
            h3map.town_merchants_stock(mem, path, [20, 20], out)

    def test_the_inputs_by_time_and_town_outlines_written_in_every_sequence(self):
        options, inputs = self.inputs({"at": 5, "pointer": [10, 20]}, {"at": 5, "rpress": [1, 2]},
                                      {"at": 9, "rrelease": [1, 2]}, {"at": 9, "keydown": "Up"},
                                      {"at": 10, "keyup": "Up"})
        self.assertEqual(options, [(h3mem.TOWN_OUTLINES, 1)])
        self.assertEqual(inputs, {5: [("pointer", [10, 20]), ("rpress", [1, 2])],
                                  9: [("rrelease", [1, 2]), ("keydown", "Up")],
                                  10: [("keyup", "Up")]})
        self.assertEqual(self.inputs(outlines=0)[0], [(h3mem.TOWN_OUTLINES, 0)])

    def test_a_sequence_s_mistakes_are_refused(self):
        for items, more in [
                ([], {"ms": 0}), ([], {"ms": 20_001}), ([], {"outlines": 2}),
                ([], {"outlines": True}), ([], {"seed": -1}), ([], {"seed": True}),
                ([{"at": 0, "pointer": [1, 1]}], {}), ([{"at": 101, "pointer": [1, 1]}], {}),
                ([{"at": 5, "pointer": [1, 1]}, {"at": 4, "pointer": [1, 1]}], {}),
                ([{"at": 5, "pointer": [800, 1]}], {}), ([{"at": 5, "pointer": [1]}], {}),
                ([{"at": 5, "keydown": "Left"}], {}), ([{"at": 5, "keyup": "Up"}], {}),
                ([{"at": 5, "keydown": "Up"}, {"at": 6, "keydown": "Up"}], {}),
                ([{"at": 5, "release": [1, 1]}], {}), ([{"at": 5, "rrelease": [1, 1]}], {}),
                ([{"at": 5, "press": [1, 1]}, {"at": 6, "click": [1, 1]}], {}),
                ([{"at": 5, "rpress": [1, 1]}, {"at": 6, "rpress": [1, 1]}], {}),
                ([{"at": 5, "pointer": [1, 1], "click": [1, 1]}], {}),
                ([{"at": 5, "hover": [1, 1]}], {})]:
            with self.subTest(items=items, more=more), self.assertRaises(ValueError):
                self.inputs(*items, **more)
        # Either button held while the other is pressed: each its own.
        self.inputs({"at": 5, "press": [1, 1]}, {"at": 6, "rpress": [1, 1]},
                    {"at": 7, "release": [1, 1]}, {"at": 8, "rrelease": [1, 1]})

    def test_the_timeline_s_lines_are_the_changes(self):
        first = {"top": ["town", "64372c"], "cursor": [0, 0, 232, 470], "due": 150,
                 "counters": [0, 0], "items": {0x97: [0, -1, "[GENRLTXT:51]"], 0x9E: [4, 1, ""]}}
        self.assertEqual(h3map.town_lines(0, {}, first), [
            "0 top town 64372c", "0 cursor 0 0 232 470", "0 due 150", "0 counters 0 0",
            "0 items 151:0:-1 158:4:1", "0 label 151 [GENRLTXT:51]"])
        now = {**first, "counters": [1, 0], "items": {0x97: [0, -1, ""], 0x9E: [4, 1, ""]}}
        self.assertEqual(h3map.town_lines(7, first, now), ["7 counters 1 0", "7 item 151 0 -1"])
        over = {"top": ["other", "641cc4"], "cursor": first["cursor"],
                "over": {"box": [1, 2, 3, 4], "items": {1: [4, 2, ""], 2: [0, -1, "[X:1]"]},
                         "pictures": [["hallcstl.def", 5, "[BLDGNEUT:10]"]]}}
        # The town's own keys left out keep their last values: no line for them.
        self.assertEqual(h3map.town_lines(9, now, over), [
            "9 top other 641cc4", "9 over 1 2 3 4", "9 over-item 1 4 2", "9 over-item 2 0 -1 [X:1]",
            "9 over-picture hallcstl.def 5 [BLDGNEUT:10]"])

    def test_the_drawn_option_and_the_screen_in_effect(self):
        # T2c1: `drawn` true or false; a frame's recorded screen the last at or before it.
        self.inputs(drawn=False)
        with self.assertRaises(ValueError):
            self.inputs(drawn=0)
        screens = [(0, "-"), (150, "a"), (200, "b")]
        self.assertIsNone(h3map.town_screen_at([(5, "a")], 4))
        self.assertEqual([h3map.town_screen_at(screens, t) for t in (0, 149, 150, 199, 900)],
                         ["-", "-", "a", "a", "b"])

    def test_every_span_and_the_music_option(self):
        # T1b2b: `every`'s milliseconds; `music` true or false; a span inside 1 to `ms`.
        self.inputs(every=[[1, 3], [99, 100]], music=True)
        self.assertEqual(h3map.town_every({"every": [[1, 3], [99, 100]]}), {1, 2, 3, 99, 100})
        self.assertEqual(h3map.town_every({}), set())
        for more in [{"music": 1}, {"every": [[0, 3]]}, {"every": [[5, 101]]},
                     {"every": [[5, 4]]}, {"every": [[5]]}, {"every": [5, 6]},
                     {"every": [[True, 3]]}]:
            with self.subTest(more=more), self.assertRaises(ValueError):
                self.inputs(**more)

    def test_the_music_lines_are_the_requests_after_the_first_asked(self):
        class Game:
            clock_dir = None
        with tempfile.TemporaryDirectory() as d:
            game = Game()
            game.clock_dir = Path(d)
            self.assertEqual(h3map.town_music(game, 100, 0), [])
            (game.clock_dir / "music").write_text("90 GRASS 0 0\n100 CstleTown 0 1\n")
            self.assertEqual(h3drive.music(game), [(90, "GRASS", 0, 0), (100, "CstleTown", 0, 1)])
            self.assertEqual(h3map.town_music(game, 100, 1), ["0 music CstleTown 0 1"])

    def test_the_changed_box(self):
        a = h3map.np.zeros((600, 800), h3map.np.uint16)
        self.assertIsNone(h3map.changed_box(a, a.copy()))
        b = a.copy()
        b[10, 20] = b[30, 25] = 1
        self.assertEqual(h3map.changed_box(a, b), [20, 10, 26, 31])

    def test_every_sequence_passes_its_checks(self):
        entries = tomllib.loads((h3map.TOWN / "sequences.toml").read_text())["sequence"]
        stills = {e["situation"]: e["town"]
                  for e in tomllib.loads((h3map.TOWN / "set.toml").read_text())["still"]}
        self.assertEqual(len({e["id"] for e in entries}), len(entries))
        for e in entries:
            h3map.town_sequence_inputs(e)
            # A still's situation and town: the same staging, its live part kept beside. Since
            # E24 M7 T3a2 a sequence may stage a situation no still has (the visits', the bars'):
            # it records its own live parts (`town_sequence`).
            if e["situation"] in stills:
                self.assertEqual(stills[e["situation"]], e["town"], e["id"])


class Lists(unittest.TestCase):
    """R6-5: a hero's `secondary` clears every level; its `diplomacy` is written after it."""

    def test_diplomacy_survives_the_secondary_skills(self):
        mem = FakeMem()
        hero = {"at": [1, 2], "diplomacy": 3, "secondary": [[7, 1], [21, 2]]}
        h3map.lists(None, mem, {"heroes": [hero]})
        record = h3mem.HEROES
        self.assertEqual(mem.bytes[record + h3mem.DIPLOMACY], 3)
        self.assertEqual(mem.bytes[record + h3mem.SECONDARY + 7], 1)
        self.assertEqual(mem.bytes[record + h3mem.SECONDARY + 21], 2)


class HotSeat(unittest.TestCase):
    """E24 M5 T5 (design §5.31): a sequence's hot seat, its start and its timeline's lines."""

    def test_a_sequence_s_hot_seat_is_checked(self):
        entry = {"id": "s", "hot_seat": ["Red", "Blue"]}
        self.assertEqual(h3map.hot_seat_of(entry),
                         {"names": ["Red", "Blue"], "duration": 10, "start": False})
        self.assertEqual(h3map.hot_seat_of({**entry, "duration": 0, "start": True}),
                         {"names": ["Red", "Blue"], "duration": 0, "start": True})
        self.assertIsNone(h3map.hot_seat_of({"id": "s"}))
        for bad in [{"id": "s", "duration": 3}, {"id": "s", "start": True},
                    {**entry, "hot_seat": ["Red"]}, {**entry, "hot_seat": ["Red", "Pale Blue"]},
                    {**entry, "hot_seat": "Red"}, {**entry, "duration": 11},
                    {**entry, "duration": True}, {**entry, "start": 1},
                    {**entry, "start": True, "status": [1, 100]}]:
            with self.assertRaises(ValueError, msg=bad):
                h3map.hot_seat_of(bad)
        options, inputs = h3map.sequence_inputs({**entry, "situation": "x", "ms": 5,
                                                 "duration": 4, "start": False})
        self.assertEqual((options, inputs), ([], {}))

    def setup_calls(self, **kwargs):
        calls = []
        game = mock.Mock(proc=None)
        game.wait.side_effect = lambda name, *_: calls.append(("wait", name))
        game.click.side_effect = lambda x, y, *_: calls.append(("click", x, y))
        game.seed.side_effect = lambda value: calls.append(("seed", value))
        with mock.patch.object(h3drive, "run"), \
                mock.patch.object(h3drive, "gold_bonus",
                                  side_effect=lambda g, players: calls.append(("gold", players))), \
                mock.patch.object(h3map.h3adv, "dismiss"):
            h3map.h3adv.to_hot_seat(game, ["Red", "Blue"], **kwargs)
        return calls[calls.index(("wait", "scenario_list")) + 2:]

    def test_the_duration_and_the_seed_are_set_before_begin(self):
        left, begin = ("click", 66, 565), ("click", 497, 553)
        self.assertEqual(self.setup_calls(duration=7, seed=5),
                         [("click", 513, 518), left, left, left, ("seed", 5), begin,
                          ("wait", "turn_dialog")])
        # The bonus opened the advanced options already; a number of rows, as to_scenario's.
        self.assertEqual(self.setup_calls(gold=2, duration=9),
                         [("gold", 2), left, begin, ("wait", "turn_dialog")])
        self.assertEqual(self.setup_calls(gold=True, duration=10), [("gold", 2), begin,
                                                                    ("wait", "turn_dialog")])
        self.assertEqual(self.setup_calls(duration=10, begin=False), [])
        with self.assertRaises(ValueError):
            self.setup_calls(duration=11)

    def test_started_hands_the_hot_seat_over_and_lets_its_sounds_play_out(self):
        with tempfile.TemporaryDirectory() as tmp, \
                mock.patch.object(h3drive, "Game"), \
                mock.patch.object(h3drive, "sounds_settled") as settled, \
                mock.patch.object(h3map.h3adv, "to_hot_seat") as seat:
            h3map.started(Path(tmp) / "map.h3m", Path(tmp), seed=3, sound=True, gold=2,
                          hot_seat={"names": ["A", "B"], "duration": 0})
            self.assertEqual(seat.call_args.kwargs,
                             {"gold": 2, "seed": 3, "duration": 0, "begin": True})
            settled.assert_called_once()
            h3map.started(Path(tmp) / "map.h3m", Path(tmp), sound=True,
                          hot_seat={"names": ["A", "B"], "begin": False})
            settled.assert_called_once()

    def test_the_humans_and_the_duration_begun_are_checked(self):
        mem = mock.Mock()
        mem.is_human.side_effect = lambda c: c < 2
        mem.begin_humans.return_value = 2
        mem.turn_duration.return_value = 10
        sit = {"heroes": [{"at": [1, 1]}, {"at": [2, 2], "owner": 2}, {"at": [3, 3], "owner": 1}]}
        h3map.check_hot_seat(mem, sit, {"names": ["A", "B"]})
        with self.assertRaisesRegex(RuntimeError, "duration"):
            h3map.check_hot_seat(mem, sit, {"names": ["A", "B"], "duration": 0})
        with self.assertRaisesRegex(RuntimeError, "humans"):
            h3map.check_hot_seat(mem, sit, {"names": ["A", "B", "C"]})
        with self.assertRaisesRegex(ValueError, "colours"):
            h3map.check_hot_seat(mem, {"heroes": sit["heroes"][:2]}, {"names": list("ABC")})

    def test_a_start_stages_nothing(self):
        self.assertEqual(h3map.start_staged({"view": [0, 0, 0], "explored": "start",
                                             "heroes": [{"at": [1, 1], "class": 2}]}), [])
        self.assertEqual(h3map.start_staged({
            "date": [1, 1, 7], "heroes": [{"at": [1, 1], "points": 3}],
            "boats": [{"at": [2, 2], "facing": 1}], "towns": [{"at": [3, 3], "built": True}]}),
            ["built", "date", "facing", "points"])
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "s.toml").write_text('view = [0, 0, 0]\nselect = { hero = [1, 1] }\n')
            with mock.patch.object(h3map, "started") as started, \
                    self.assertRaisesRegex(ValueError, "stages nothing"):
                h3map.stage_start(Path(tmp) / "s.toml", Path(tmp) / "out", hot_seat={})
        started.assert_not_called()

    def test_the_timeline_s_hot_seat_lines_where_they_change(self):
        base = {"view": [0, 0, 0], "objects": [0], "cycles": [0, 0], "cursor": [1, 0, 700, 300],
                "arrows": []}
        seat = lambda t, shown, covered, timer: {  # noqa: E731
            **base, "t": t, "shown": [shown], "covered": [covered], "timer": timer}
        lines = h3map.map_timeline([seat(0, 0, 0, [1, 1]), seat(1, 0, 0, [1, 0]),
                                    seat(2, 1, 1, [0, 0]), seat(3, 1, 0, [0, 0])])
        self.assertEqual([line for line in lines if line.split()[1] in
                          ("shown", "covered", "timer")],
                         ["1 timer 1 0", "2 shown 1", "2 covered 1", "2 timer 0 0",
                          "3 covered 0"])
        self.assertFalse([line for line in h3map.map_timeline([{**base, "t": 0}])
                          if line.split()[1] in ("shown", "covered", "timer")])

    def test_the_clock_s_lines(self):
        # E24 M5 T5 part four (design §5.32): a warning in its millisecond, the chat where it
        # changes (never at 0).
        base = {"view": [0, 0, 0], "objects": [0], "cycles": [0, 0], "cursor": [1, 0, 700, 300],
                "arrows": []}
        lines = h3map.map_timeline([
            {**base, "t": 0, "chat": [0]},
            {**base, "t": 30001, "chat": [1, -1], "warning": [20000]},
            {**base, "t": 30060, "chat": [1, 30060]},
            {**base, "t": 50040, "chat": [0]}])
        self.assertEqual([line for line in lines if line.split()[1] in ("chat", "warning")],
                         ["30001 chat 1 -1", "30001 warning 20000", "30060 chat 1 30060",
                          "50040 chat 0"])

    def test_the_chat_s_new_lines(self):
        a, b, c = ["a", 1], ["b", 1], ["c", 0]
        self.assertEqual(h3map.chat_added([], [a]), [a])
        self.assertEqual(h3map.chat_added([a, b], [b, c]), [c])
        self.assertEqual(h3map.chat_added([a, b], [b]), [])
        self.assertEqual(h3map.chat_added([a], [a, a]), [a])
        self.assertEqual(h3map.chat_added([a, b], [a, b]), [])

    def test_what_the_original_drew(self):
        # E24 L9b: a pickup's sound among the seven, an empty hut's message among the three.
        entry = {"id": "x", "situation": "x", "ms": 5}
        for drew in ({}, {"pickup": 6}, {"empty": 2}):
            h3map.sequence_inputs({**entry, "drew": drew})
        for drew in ([], {"pickup": 7}, {"empty": 3}, {"empty": True}, {"other": 0}):
            with self.assertRaises(ValueError):
                h3map.sequence_inputs({**entry, "drew": drew})

    def test_the_hot_seat_sequences_pass_their_checks(self):
        # Every one in `sequences.toml` since E24 M5 T6c (`to-record.toml` removed).
        kept = tomllib.loads((CLIENTS / "map/sequences.toml").read_text())["sequence"]
        entries = [e for e in kept if "hot_seat" in e]
        self.assertTrue(entries)
        for e in entries:
            h3map.sequence_inputs(e)
            path = CLIENTS / "map/situations" / f"{e['situation']}.toml"
            sit = tomllib.loads(path.read_text())
            h3map.check_situation(path, sit, sequence=True)
            if h3map.hot_seat_of(e)["start"]:
                self.assertEqual(h3map.start_staged(sit), [], e["id"])


class KeptLiveParts(unittest.TestCase):
    """R6-7: `frames` keeps a live part in `timelines/` only for a sequence of `sequences.toml`;
    a sound run's too since E24 M5 T5 part three (the hot seat's, which `drawn` visits)."""

    def test_a_scratch_file_s_stays_with_the_run(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            timelines, committed, scratch = tmp / "timelines", tmp / "seq.toml", tmp / "x.toml"
            timelines.mkdir()
            committed.write_text('[[sequence]]\nid = "a"\nsituation = "s"\nms = 5\n\n'
                                 '[[sequence]]\nid = "b"\nsituation = "s"\nms = 5\nsound = true\n')
            scratch.write_text('[[sequence]]\nid = "c"\nsituation = "s"\nms = 5\n')

            def ran(entry, here, sparse=False):
                here.mkdir(parents=True, exist_ok=True)
                (here / "timeline.txt").write_text("0 view 0 0 0\n")
                (here / "live.toml").write_text("k = 0\n")
                return [], 0

            with mock.patch.object(h3map, "SEQUENCES", committed), \
                    mock.patch.object(h3map, "TIMELINES", timelines), \
                    mock.patch.object(h3map, "sequence", side_effect=ran), \
                    contextlib.redirect_stdout(io.StringIO()) as said:
                h3map.run_frames(["--no-check", "--out", str(tmp / "out")])
                h3map.run_frames(["--sequences", str(scratch), "--no-check", "--out",
                                  str(tmp / "out")])
            self.assertEqual(sorted(p.name for p in timelines.iterdir()),
                             ["a-live.toml", "b-live.toml"])
            self.assertIn("c: not of seq.toml", said.getvalue())


class EngineBinaries(unittest.TestCase):
    """R6-12: the engine's binaries checked once, a missing one said clearly, a stale one warned
    of; a failure fails its own start or sequence only."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name)
        self.engine, self.sources = self.tmp / "debug", self.tmp / "crates"
        self.engine.mkdir()
        (self.sources / "a/src").mkdir(parents=True)
        (self.sources / "a/src/lib.rs").write_text("")
        patch = mock.patch.dict(os.environ, {"H3_ENGINE": str(self.engine)})
        patch.start()
        self.addCleanup(patch.stop)

    def test_a_missing_binary_is_named_with_the_build(self):
        (self.engine / "h3").write_text("")
        with self.assertRaisesRegex(RuntimeError, r"`h3-server` not in .*cargo build --locked"):
            h3map.check_engine(self.sources)

    def test_a_binary_older_than_a_source_is_warned_of(self):
        for name in h3map.ENGINE_BINARIES:
            (self.engine / name).write_text("")
        with contextlib.redirect_stderr(io.StringIO()) as said:
            h3map.check_engine(self.sources)
        self.assertEqual(said.getvalue(), "")
        later = time.time() + 60
        os.utime(self.sources / "a/src/lib.rs", (later, later))
        with contextlib.redirect_stderr(io.StringIO()) as said:
            h3map.check_engine(self.sources)
        self.assertIn("older than", said.getvalue())

    def test_engine_goes_on_past_a_failed_start(self):
        situations = self.tmp / "situations"
        (situations / "kept").mkdir(parents=True)
        sit = {"view": [0, 0, 0]}
        lines = []
        for ident in ("one", "two"):
            (situations / f"{ident}.toml").write_text("view = [0, 0, 0]\n")
            (situations / "kept" / f"{ident}.toml").write_text(
                f'situation = "{h3map.situation_digest(sit)}"\n')
            lines.append(f'[[situation]]\nid = "{ident}"\nengine = {{}}\n')
        (situations / "set.toml").write_text("\n".join(lines))
        with mock.patch.object(h3map, "SITUATIONS", situations), \
                mock.patch.object(h3map, "check_engine"), \
                mock.patch.object(h3map, "engine_map", side_effect=FileNotFoundError("h3")) as m, \
                contextlib.redirect_stdout(io.StringIO()) as said:
            self.assertEqual(h3map.run_engine(["--out", str(self.tmp / "out")]), 1)
        self.assertEqual(m.call_count, 2)
        self.assertIn("two: FAILED (FileNotFoundError", said.getvalue())

    def sequences(self):
        timelines, situations = self.tmp / "timelines", self.tmp / "situations"
        timelines.mkdir()
        situations.mkdir()
        (situations / "s.toml").write_text("view = [0, 0, 0]\n")
        digest = h3map.situation_digest({"view": [0, 0, 0]})
        lines = []
        for ident in ("one", "two"):
            (timelines / f"{ident}-live.toml").write_text(f'situation = "{digest}"\n')
            lines.append(f'[[sequence]]\nid = "{ident}"\nsituation = "s"\nms = 5\n'
                         'script = ["0 end-turn"]\n')
        (self.tmp / "seq.toml").write_text("\n".join(lines))
        return [mock.patch.object(h3map, "SEQUENCES", self.tmp / "seq.toml"),
                mock.patch.object(h3map, "TIMELINES", timelines),
                mock.patch.object(h3map, "SITUATIONS", situations)]

    def test_a_scripted_sequence_s_humans(self):
        # E24 L12 (MCL-Q83 (a)): a hot seat's players, else Red alone; the others computers.
        self.assertEqual(h3map.humans_of({"id": "a"}), "0")
        self.assertEqual(h3map.humans_of({"id": "b", "hot_seat": ["Red", "Blue"]}), "0,1")

    def test_drawn_says_the_missing_binaries_once_and_draws_no_scripted_one(self):
        with contextlib.ExitStack() as stack:
            for patch in self.sequences():
                stack.enter_context(patch)
            ours = stack.enter_context(mock.patch.object(h3map, "ours_frames"))
            said = stack.enter_context(contextlib.redirect_stdout(io.StringIO()))
            failed, broken = h3map.drawn_sequences([], self.tmp / "out", False)
        self.assertEqual((failed, broken), (2, 2))
        ours.assert_not_called()
        self.assertEqual(said.getvalue().count("not in"), 1)

    def test_drawn_goes_on_past_a_missing_binary(self):
        with contextlib.ExitStack() as stack:
            for patch in self.sequences():
                stack.enter_context(patch)
            stack.enter_context(mock.patch.object(h3map, "check_engine"))
            stack.enter_context(mock.patch.object(h3map, "scripted", return_value=[]))
            ours = stack.enter_context(mock.patch.object(
                h3map, "ours_frames", side_effect=[FileNotFoundError("h3"), "x"]))
            stack.enter_context(contextlib.redirect_stdout(io.StringIO()))
            failed, broken = h3map.drawn_sequences([], self.tmp / "out", False)
        self.assertEqual(ours.call_count, 2)
        self.assertEqual((failed, broken), (2, 2))

    def test_drawn_passes_by_a_sequence_not_drawn_yet(self):
        # E24 M7 T6c2: `drawn = false` (recorded before the viewer draws it) neither drawn nor
        # failed, the others as before.
        with contextlib.ExitStack() as stack:
            for patch in self.sequences():
                stack.enter_context(patch)
            seq = self.tmp / "seq.toml"
            seq.write_text(seq.read_text().replace('id = "one"\n', 'id = "one"\ndrawn = false\n'))
            stack.enter_context(mock.patch.object(h3map, "check_engine"))
            stack.enter_context(mock.patch.object(h3map, "scripted", return_value=[]))
            ours = stack.enter_context(mock.patch.object(
                h3map, "ours_frames", side_effect=FileNotFoundError("h3")))
            said = stack.enter_context(contextlib.redirect_stdout(io.StringIO()))
            failed, broken = h3map.drawn_sequences([], self.tmp / "out", False)
        self.assertEqual(ours.call_count, 1)
        self.assertEqual((failed, broken), (1, 1))
        self.assertIn("sequences/one: not drawn yet", said.getvalue())


class KeptTexts(unittest.TestCase):
    """R6-11: what `h3lod.label` keeps between labels is what `h3-map-view`'s `tests/texts.rs`
    accepts, character for character."""

    def rust_kept(self):
        text = (CLIENTS / "crates/h3-map-view/tests/texts.rs").read_text()
        literal = re.search(r'^const KEPT: &str = "(.*)";$', text, re.M).group(1)
        return set(codecs.decode(literal, "unicode_escape"))

    def test_kept_is_the_test_s_set(self):
        rust = self.rust_kept()
        python = {chr(c) for c in range(0x3100) if re.fullmatch(h3lod.KEPT, chr(c))}
        self.assertEqual(python, rust)
        self.assertIsNone(h3lod.LABELLED.fullmatch("[ADVEVENT:٣]"))  # an Arabic-Indic 3

    def test_a_no_break_space_is_another_piece(self):
        self.assertIsNone(h3lod.LABELLED.fullmatch("12\xa0"))
        with mock.patch.object(h3lod, "pieces", return_value=[]):
            self.assertEqual(h3lod.by_pieces("\xa0"), "[other: 1 characters]")
            self.assertEqual(h3lod.by_pieces(" 12, 3"), " 12, 3")

    def test_every_kept_text_is_labelled_as_it_stands(self):
        count = 0
        for path in sorted((CLIENTS / "map/timelines").glob("*-live.toml")):
            part = tomllib.loads(path.read_text())
            texts = [t for m in part.get("message", []) for t in m.get("texts", [])]
            texts += [p[2] for m in part.get("message", []) for p in m["pictures"] if len(p) > 2]
            texts += [t for u in part.get("level_up", []) for t in u.get("texts", [])]
            texts += [f["text"] for f in part.get("found", [])]
            for text in texts:
                self.assertTrue(h3lod.LABELLED.fullmatch(text), f"{path.name}: {json.dumps(text)}")
            count += len(texts)
        self.assertGreaterEqual(count, 353)

    def test_every_town_text_kept_is_labelled_as_it_stands(self):
        """E24 M7 T1b2a: the town screen's kept files (the stills' and the sequences' live parts,
        the timelines' texts: a `label`, `item`, `over-item` and `over-picture` line's last
        field) hold labels only (ADR-0009)."""
        count = 0
        town = CLIENTS / "map/town"
        for path in sorted([*(town / "kept").glob("*.toml"), *(town / "timelines").glob("*.toml")]):
            part = tomllib.loads(path.read_text())
            # E24 M7 T4b1: a hall still's items (the hall's, the dialog's) and hovers' texts too.
            texts = [i[3] for i in [*part.get("items", []), *part.get("hall", []),
                                    *part.get("build", [])]]
            texts += [h[2] for h in [*part.get("hovers", []), *part.get("dialog_hovers", [])]]
            for text in texts:
                if text:
                    self.assertTrue(h3lod.LABELLED.fullmatch(text),
                                    f"{path.name}: {json.dumps(text)}")
                    count += 1
        fields = {"label": 1, "item": 3, "over-item": 3, "over-picture": 2}
        for path in sorted((town / "timelines").glob("*.txt")):
            for line in path.read_text().splitlines():
                parts = line.split(" ")
                if parts[1] in fields and len(parts) > 2 + fields[parts[1]]:
                    text = " ".join(parts[2 + fields[parts[1]]:])
                    self.assertTrue(h3lod.LABELLED.fullmatch(text), f"{path.name}: {line}")
                    count += 1
        self.assertGreaterEqual(count, 1000)


class LevelUpHero(unittest.TestCase):
    """E24 M5 T6c (design §5.34; TRAPS "A level-up in another player's turn names the wrong
    hero"): a level-up after a battle another player's hero won is that hero's, with its
    level; every other one the selected hero's (`Mem.level_up_box`)."""

    class Mem:
        def __init__(self, box, current, heroes):
            self.box, self.current, self.heroes = box, current, heroes

        def level_up_box(self):
            return self.box

        def current_player(self):
            return self.current

        def hero(self, index):
            return self.heroes[index]

    def test_a_defender_s_level_up_in_a_computer_s_turn(self):
        # seat-defend-level: Tan's turn (2), its hero 98 selected; Red's Yog (96) won, level 2.
        box = {"hero": 98, "level": 1, "chosen": 0}
        mem = self.Mem(box, 2, {96: {"owner": 0, "hero_level": 2},
                                98: {"owner": 2, "hero_level": 1}})
        self.assertEqual(h3map.level_up_of(mem, 96), {"hero": 96, "level": 2, "chosen": 0})
        # No battle won, or won by the current player's hero: the box as it reads.
        self.assertIs(h3map.level_up_of(mem, None), box)
        self.assertIs(h3map.level_up_of(mem, 98), box)
        mem.box = None
        self.assertIsNone(h3map.level_up_of(mem, 96))

    def test_every_kept_level_up_names_its_portrait_s_hero(self):
        # The situations give no portrait: a hero shows its type's, `hpl<index>..`.
        count = 0
        for path in sorted((CLIENTS / "map/timelines").glob("*-live.toml")):
            for u in tomllib.loads(path.read_text()).get("level_up", []):
                portraits = [p[0] for p in u["pictures"] if p[0].startswith("hpl")]
                self.assertEqual(portraits, [f"hpl{u['hero']:03d}" + portraits[0][6:]],
                                 f"{path.name} at {u['at']}")
                count += 1
        self.assertGreaterEqual(count, 22)


class CreatureDialogs(unittest.TestCase):
    """E24 M6 T1b1 part two: the creature dialog's recordings, their entries checked, ours'
    digests of the boxes in order and drawn.txt read back as written."""

    def entries(self, text):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(h3map, "CREATURE",
                                                                     Path(tmp)):
            (Path(tmp) / "set.toml").write_text(text)
            return h3map.creature_entries()

    def test_the_kept_set_reads(self):
        ids = [e["id"] for e in h3map.creature_entries()]
        self.assertIn("dismiss", ids)
        self.assertEqual(len(ids), len(set(ids)))

    def test_an_entry_s_refusals(self):
        base = 'id = "a"\nsituation = "s"\n'
        self.assertEqual(self.entries(f"[[dialog]]\n{base}slot = 2\n")[0]["slot"], 2)
        for rest, why in [("slot = 7\n", "slot past 6"), ("slot = 0\nother = 1\n", "unknown"),
                          ('slot = 0\nopen = "middle"\n', "`open`"),
                          ('slot = 0\npress = "upgrade"\n', "`press`"),
                          ('slot = 0\nopen = "right"\npress = "luck"\n', "after a left")]:
            with self.assertRaises(ValueError) as refused:
                self.entries(f"[[dialog]]\n{base}{rest}")
            self.assertIn(why, str(refused.exception))

    def test_the_digest_is_of_the_boxes_in_order(self):
        import numpy as np

        screen = np.arange(600 * 800, dtype=np.uint16).reshape(600, 800)
        a, b = [0, 0, 2, 2], [10, 10, 3, 1]
        self.assertNotEqual(h3map.creature_digest(screen, [a, b]),
                            h3map.creature_digest(screen, [b, a]))
        other = screen.copy()
        other[100, 100] = 0
        self.assertEqual(h3map.creature_digest(screen, [a, b]),
                         h3map.creature_digest(other, [a, b]))

    def test_the_digests_written_read_back(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(h3map, "CREATURE",
                                                                     Path(tmp)):
            self.assertEqual(h3map.creature_drawn_digests(), {})
            kept = {"b": ("00ff", [2, 1]), "a": ("abcd", [2, 0])}
            h3map.write_creature_digests(kept)
            self.assertEqual(h3map.creature_drawn_digests(), kept)


class HeroScreens(unittest.TestCase):
    """E24 M6 T3b1: the hero screen's recordings, their entries checked and drawn.txt read back
    as written."""

    def entries(self, text):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(h3map, "HERO", Path(tmp)):
            (Path(tmp) / "set.toml").write_text(text)
            return h3map.hero_entries()

    def test_the_kept_set_reads(self):
        entries = h3map.hero_entries()
        ids = [e["id"] for e in entries]
        self.assertIn("map", ids)
        self.assertEqual(len(ids), len(set(ids)))
        # Every entry recorded (since T3c2a one differs: `worn-to-backpack-gap`, MCL-Q205).
        self.assertTrue(all(isinstance(e.get("differing"), int) for e in entries))
        self.assertEqual(set(h3map.hero_drawn_digests()), set(ids))

    def test_an_entry_s_refusals(self):
        base = 'id = "a"\nsituation = "s"\n'
        self.assertEqual(self.entries(f'[[screen]]\n{base}open = "list"\n')[0]["open"], "list")
        for rest, why in [("other = 1\n", "unknown"), ('open = "town"\n', "`open`"),
                          ('inputs = ["tap:1,2"]\n', "no input"),
                          ('inputs = ["hover:1"]\n', "no input"),
                          ('inputs = ["rpress:1,2", "click:3,4"]\n', "comes last"),
                          ('pointer = "away"\n', "`pointer`")]:
            with self.assertRaises(ValueError) as refused:
                self.entries(f"[[screen]]\n{base}{rest}")
            self.assertIn(why, str(refused.exception))
        # E24 M6 T3c2b1: a right click anywhere (its question's box modal).
        clicked = self.entries(f'[[screen]]\n{base}inputs = ["rclick:1,2", "click:3,4"]\n')
        self.assertEqual(clicked[0]["inputs"][0], "rclick:1,2")
        # E24 M6 T9: a press and its release apart, over another item.
        apart = self.entries(f'[[screen]]\n{base}inputs = ["press:1,2", "release:3,4"]\n')
        self.assertEqual(apart[0]["inputs"], ["press:1,2", "release:3,4"])

    def test_the_inputs_points_and_the_kept_pointer(self):
        # E24 M6 T3b2a: a point from the screen's corner (64, 7); the pointer kept at the last.
        self.assertEqual(h3map.hero_point("hover:10,20"), (74, 27))
        kept = {"inputs": ["hover:1,2", "hover:10,20"], "pointer": "keep"}
        self.assertEqual(h3map.hero_pointer(kept), (74, 27))
        self.assertIsNone(h3map.hero_pointer({**kept, "pointer": "park"}))
        self.assertIsNone(h3map.hero_pointer({"pointer": "keep"}))

    def test_a_press_comes_last_and_a_right_press_holds_the_pointer(self):
        # E24 M6 T3b2b1: a click parks the pointer after it (its box's cursor off the boxes); a
        # right press holds it, its box hiding the mouse: no park, no square masked.
        clicked = {"inputs": ["hover:1,2", "click:10,20"]}
        self.assertEqual(self.entries('[[screen]]\nid = "a"\nsituation = "s"\n'
                                      'inputs = ["hover:1,2", "rpress:10,20"]\n')[0]["id"], "a")
        self.assertTrue(h3map.hero_parks(clicked))
        self.assertFalse(h3map.hero_held(clicked))
        held = {"inputs": ["rpress:10,20"]}
        self.assertTrue(h3map.hero_held(held))
        self.assertFalse(h3map.hero_parks({**held, "pointer": "park"}))
        self.assertIsNone(h3map.hero_pointer(held))
        self.assertFalse(h3map.hero_parks({}))
        # T3b2b2: a right press whose box is a question (modal, the cursor shown) keeps the
        # pointer's square masked.
        self.assertEqual(h3map.hero_pointer({**held, "pointer": "keep"}), (74, 27))

    def test_the_digests_written_read_back(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(h3map, "HERO", Path(tmp)):
            self.assertEqual(h3map.hero_drawn_digests(), {})
            # Since T3c1 a digest with the modal creature dialog's group and frame.
            kept = {"b": ("00ff", None), "a": ("abcd", [2, 5])}
            h3map.write_hero_digests(kept)
            self.assertEqual(h3map.hero_drawn_digests(), kept)


class SplitDialogs(unittest.TestCase):
    """E24 M6 T1b2: the split dialog's recordings, their entries checked, the inputs' points for
    ours, the cursor's mask and drawn.txt read back as written."""

    def entries(self, text):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(h3map, "SPLIT", Path(tmp)):
            (Path(tmp) / "set.toml").write_text(text)
            return h3map.split_entries()

    def test_the_kept_set_reads(self):
        ids = [e["id"] for e in h3map.split_entries()]
        self.assertIn("ok", ids)
        self.assertEqual(len(ids), len(set(ids)))

    def test_an_entry_s_refusals(self):
        base = 'id = "a"\nsituation = "s"\n'
        kept = self.entries(f'[[dialog]]\n{base}from = 0\nto = 2\ninputs = ["key:enter", '
                            f'"release", "type:12", "click:4,5"]\npointer = "keep"\n')[0]
        self.assertEqual(kept["to"], 2)
        for rest, why in [("from = 0\nto = 7\n", "past 6"), ("from = 1\nto = 1\n", "twice"),
                          ("from = 0\nto = 1\nother = 1\n", "unknown"),
                          ('from = 0\nto = 1\ninputs = ["jump:1"]\n', "no input"),
                          ('from = 0\nto = 1\ninputs = ["release:1"]\n', "no input"),
                          ('from = 0\nto = 1\ninputs = ["key:tab"]\n', "no such key"),
                          ('from = 0\nto = 1\npointer = "away"\n', "`pointer`")]:
            with self.assertRaises(ValueError) as refused:
                self.entries(f"[[dialog]]\n{base}{rest}")
            self.assertIn(why, str(refused.exception))

    def test_ours_take_the_points_on_the_screen(self):
        corner = [177, 20]
        self.assertEqual(h3map.split_ours_input("press:120,202", corner), "press:297,222")
        for kept in ("click:ok", "type:12,3", "release", "key:enter"):
            self.assertEqual(h3map.split_ours_input(kept, corner), kept)

    def test_the_cursor_s_square_is_masked(self):
        import numpy as np

        screen = h3map.np.ones((600, 800), dtype=h3map.np.uint16)
        self.assertIs(h3map.split_masked(screen, None), screen)
        masked = h3map.split_masked(screen, [100, 50])
        self.assertEqual(int((masked == 0).sum()), 48 * 48)
        self.assertEqual(int(masked[42:90, 92:140].sum()), 0)
        self.assertEqual(int(screen.sum()), 600 * 800)
        box = [90, 40, 60, 60]
        self.assertNotEqual(h3map.split_digest(screen, box, None, None),
                            h3map.split_digest(screen, box, None, [100, 50]))
        self.assertEqual(h3map.split_digest(screen, None, "0:0:8", None),
                         h3map.split_digest(masked, None, "0:0:8", [1, 1]))

    def test_the_digests_written_read_back(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(h3map, "SPLIT", Path(tmp)):
            self.assertEqual(h3map.split_drawn_digests(), {})
            kept = {"b": ("00ff", [177, 20], None), "a": ("abcd", [177, 20], [207, 288])}
            h3map.write_split_digests(kept)
            self.assertEqual(h3map.split_drawn_digests(), kept)


class ArmyDialogs(unittest.TestCase):
    """E24 M6 T1c1: the army dialog's recordings, their entries checked, the inputs' points for
    ours (the parked pointer's hover added) and drawn.txt read back as written; since T1c2 the
    moves' inputs, `closed`, ours' boxes and lines and the creature's frame."""

    def entries(self, text):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(h3map, "ARMY", Path(tmp)):
            (Path(tmp) / "set.toml").write_text(text)
            return h3map.army_entries()

    def test_the_kept_set_reads(self):
        entries = h3map.army_entries()
        ids = [e["id"] for e in entries]
        self.assertIn("guards", ids)
        self.assertEqual(len(ids), len(set(ids)))
        # Since T1c2 an entry `closed` by its OK is compared by its armies, no pixels.
        self.assertTrue(all(e.get("differing") == 0 or e.get("closed") for e in entries))
        self.assertTrue(any(e.get("closed") for e in entries))

    def test_an_entry_s_refusals(self):
        base = 'id = "a"\nsituation = "s"\n'
        kept = self.entries(f'[[dialog]]\n{base}step = "up"\ninputs = ["hover:upper:2", '
                            f'"click:4,5", "down:shift", "up:shift"]\npointer = "keep"\n')[0]
        self.assertEqual(kept["step"], "up")
        # T1c2's inputs and `closed`.
        moves = self.entries(f'[[dialog]]\n{base}step = "up"\ninputs = ["press:left", "move:1,2", '
                             f'"release", "rpress:lower:1", "rrelease", "type:3", "key:enter", '
                             f'"step:down"]\nclosed = true\n')[0]
        self.assertTrue(moves["closed"])
        for rest, why in [('step = "north"\n', "no such step"),
                          ('step = "up"\nother = 1\n', "unknown"),
                          ('step = "up"\ninputs = ["jump:1"]\n', "no input"),
                          ('step = "up"\ninputs = ["down:ctrl"]\n', "no input"),
                          ('step = "up"\ninputs = ["key:space"]\n', "no input"),
                          ('step = "up"\ninputs = ["step:north"]\n', "no input"),
                          ('step = "up"\npointer = "away"\n', "`pointer`")]:
            with self.assertRaises(ValueError) as refused:
                self.entries(f"[[dialog]]\n{base}{rest}")
            self.assertIn(why, str(refused.exception))

    def test_ours_take_the_points_on_the_screen(self):
        corner = [125, 102]
        self.assertEqual(h3map.army_ours_input("hover:10,20", corner), "hover:135,122")
        for kept in ("click:upper:3", "hover:ok", "down:shift"):
            self.assertEqual(h3map.army_ours_input(kept, corner), kept)
        calls = []
        self.assertEqual(h3map.army_ours_input("rpress:10,20", corner), "rpress:135,122")
        calls = []
        shown = "box 1 2 3 4\nbox 5 6 7 8\narmy hero 0:1:2\n"
        with mock.patch.object(h3map, "run", lambda *a: calls.append(a) or shown):
            boxes, lines = h3map.army_ours({"situation": "s", "step": "up",
                                            "inputs": ["hover:ok"]}, corner, Path("o.png"))
            h3map.army_ours({"situation": "s", "step": "up", "inputs": ["hover:ok"],
                             "pointer": "keep"}, corner, Path("o.png"), [2, 4])
            # A right press held: the pointer not parked; nor once closed.
            h3map.army_ours({"situation": "s", "step": "up", "inputs": ["rpress:lower:1"]},
                            corner, Path("o.png"))
            h3map.army_ours({"situation": "s", "step": "up", "inputs": ["click:ok"],
                             "closed": True}, corner, Path("o.png"))
        self.assertEqual(boxes, [[1, 2, 3, 4], [5, 6, 7, 8]])
        self.assertEqual(h3map.army_line(lines, "army hero"), "0:1:2")
        self.assertIsNone(h3map.army_line(lines, "army upper"))
        self.assertEqual(calls[0][-2:], ("--input", "hover:790,595"))
        self.assertEqual(calls[1][-4:], ("--input", "hover:ok", "--shown", "2,4"))
        self.assertEqual(calls[2][-2:], ("--input", "rpress:lower:1"))
        self.assertEqual(calls[3][-2:], ("--input", "click:ok"))
        self.assertEqual(h3map.army_lines_digest(lines),
                         h3map.army_lines_digest(["army hero 0:1:2", "box 0 0 0 0"]))

    def test_the_digests_written_read_back(self):
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(h3map, "ARMY", Path(tmp)):
            self.assertEqual(h3map.army_drawn_digests(), {})
            kept = {"b": ("00ff", [125, 102], None, None),
                    "a": ("abcd", [125, 102], [246, 260], [2, 4])}
            h3map.write_army_digests(kept)
            self.assertEqual(h3map.army_drawn_digests(), kept)



class CastTables(unittest.TestCase):
    """E24 M6 T5d1 (design-m6 §6.23): a cast's box by its record, the spell by the clicked
    place."""

    def test_a_casts_box_names_its_record(self):
        with mock.patch.object(h3map, "labels", side_effect=lambda texts, own=(): [
                {"text 336": "[GENRLTXT:336]", "a sign": "[the map's text]"}[t]
                for t in texts]):
            self.assertEqual(h3map.told_record({"texts": ["text 336"]}), 336)
            self.assertEqual(h3map.told_record({"texts": ["a sign"]}), -2)
        self.assertEqual(h3map.told_record({"texts": []}), -2)

    def test_the_clicked_place_gives_the_spell(self):
        spells = [6, 7] + [-1] * 10
        self.assertEqual(h3map.clicked_spell([("click", [246, 123])], spells), 6)
        self.assertEqual(h3map.clicked_spell([("pointer", [246, 123]),
                                              ("click", [332, 150])], spells), 7)
        self.assertEqual(h3map.clicked_spell([("click", [100, 100])], spells), -1)
        self.assertEqual(h3map.clicked_spell([("click", [246, 123])], None), -1)
        self.assertEqual(h3map.clicked_spell([], spells), -1)

    def test_a_relocations_reveal_is_the_tiles_newly_explored(self):
        # E24 M6 T5d2b1: two levels of a side of 3, by level, row and column.
        before = ["000", "010", "111", "000", "000", "000"]
        after = ["010", "011", "111", "000", "000", "100"]
        self.assertEqual(h3map.newly_explored(before, after),
                         [[1, 0, 0], [2, 1, 0], [0, 2, 1]])
        self.assertEqual(h3map.newly_explored(None, after), [])

    def test_a_jump_is_more_than_a_step_of_the_same_hero(self):
        # E24 L1 (design-last §9.17): a teleporter's, by the selected hero a millisecond apart.
        here = (3, [5, 4, 0, 0])
        for now, told in (((3, [6, 5, 0, 2]), False), ((3, [24, 22, 0, 0]), True),
                          ((3, [5, 4, 1, 0]), True), ((4, [24, 22, 0, 0]), False),
                          ((-1, []), False)):
            self.assertEqual(h3map.leapt(here, now), told, now)

    def test_a_jump_s_table_holds_the_exit_the_army_and_the_tiles_shown(self):
        mem = mock.Mock()
        mem.game.return_value = 0
        mem.selected.return_value = (3, [1, 0, 0, 0])
        mem.read.return_value = struct.pack("<14i", 0, 2, *[-1] * 5, 10, 1, *[0] * 5)
        mem.explored_rows.return_value = ["01", "00"]
        table = tomllib.loads(h3map.leap_toml(mem, [1, 0, 0, 2], ["00", "00"], 100))["leap"][0]
        self.assertEqual((table["at"], table["to"], table["revealed"]),
                         (100, [1, 0, 0], [[1, 0, 0]]))
        self.assertEqual(table["army"][:3], [[0, 10], [2, 1], [-1, 0]])

    def test_a_prisoner_freed_is_the_one_hero_come(self):
        # E24 L1 (design-last §9.16): its row of the live part's, its id and the kingdom with it.
        mem = mock.Mock()
        mem.current_player.return_value = 0
        hero = {"owner": 0, "index": 5, "tile": [5, 5, 0], "name": "Own"}
        mem.heroes.return_value = [{**hero, "index": 1}, hero, {**hero, "owner": 1, "index": 9}]
        mem.map_heroes.return_value = ([[6, 5, 0, 2, 2, 0, -1, -1], [5, 5, 0, 0, 2, 0, -1, -1]], [])
        mem.kingdom.return_value = {"heroes": [], "quests": 0}
        with mock.patch.object(h3map, "ids_from", return_value=["Type"] * 9):
            table = tomllib.loads(h3map.freed_toml(mem, {1}, 7))["freed"][0]
            self.assertEqual((table["at"], table["id"], table["own_name"]), (7, 5, 1))
            self.assertEqual(table["hero"][:2], [5, 5])
            with self.assertRaises(RuntimeError):
                h3map.freed_toml(mem, {1, 5}, 7)

    def test_a_scuttled_boat_is_one_used_as_the_book_opened_and_no_more(self):
        # E24 M6 T5e (design-m6 §6.27): Scuttle Boat's `scuttled`, beside the boats moved.
        boat = {"index": 0, "used": True, "tile": [18, 13, 0], "type": 1, "facing": 2}
        other = {"index": 1, "used": True, "tile": [20, 13, 0], "type": 0, "facing": 2}
        mem = mock.Mock()
        mem.boats.return_value = [{**boat, "used": False}, other]
        mem.selected.return_value = (0, [12, 14, 0])
        mem.mana.return_value = 22
        mem.explored_rows.return_value = []
        casting = {"at": 300, "spell": 1, "hero": 0, "mana": 30, "boats": [boat, other]}
        table = tomllib.loads(h3map.cast_toml(mem, casting, 864))["cast"][0]
        self.assertEqual((table["scuttled"], table["boats"]), ([[18, 13, 0]], []))
        self.assertEqual((table["spent"], table["mana"], table["to"]), (864, 22, [12, 14, 0]))

    def test_town_portals_list_is_its_towns_entrances_and_names(self):
        # E24 M6 T5e part B (design-m6 §6.28): `gate`, each town's entrance and its name's
        # record in TownName.txt (a situation's own name as its text), absent without a list.
        names = h3map.ids_from("TownName.txt", 0)
        mem = mock.Mock()
        mem.town_name.side_effect = lambda i: {3: names[2], 5: "Own Town"}[i]
        mem.town.side_effect = lambda i: {"place": {3: [14, 15, 0], 5: [28, 20, 0]}[i]}
        with mock.patch.object(h3map, "OWN_TOWN_NAMES", {"Own Town"}):
            towns = h3map.gate_towns(mem, [3, 5])
        self.assertEqual(towns, [[14, 15, 0, 2], [28, 20, 0, "Own Town"]])
        mem.town_name.side_effect = lambda i: "Nowhere at all"
        with self.assertRaises(RuntimeError):
            h3map.gate_towns(mem, [3])
        mem = mock.Mock()
        mem.boats.return_value = []
        mem.selected.return_value = (0, [9, 12, 0])
        mem.mana.return_value = 30
        mem.explored_rows.return_value = []
        casting = {"at": 300, "spell": 9, "hero": 0, "mana": 30, "boats": [], "gate": towns}
        table = tomllib.loads(h3map.cast_toml(mem, casting, None))["cast"][0]
        self.assertEqual((table["gate"], table["spent"]), (towns, -1))
        del casting["gate"]
        self.assertNotIn("gate", tomllib.loads(h3map.cast_toml(mem, casting, None))["cast"][0])

    def test_a_popup_is_kept_by_what_it_was_built_of(self):
        # E24 M6 T9 (design-m6 §6.58): a monster's creature, count and under Visions its answer by
        # its record (the price of gold's), a hero's window, its army as the popup's items show it.
        mem = mock.Mock()
        mem.view.return_value, mem.view_level.return_value = (3, 6), 0
        mem.tile_word.return_value = {"word": 0x7005, "subclass": 13}
        popup = {"of": "monster", "cell": [5, 4], "texts": ["Several Archangels"], "ids": [],
                 "stacks": [], "bonuses": []}
        table = tomllib.loads(h3map.popup_toml(mem, popup, 300))["popup"][0]
        self.assertEqual(table, {"at": 300, "cell": [5, 4], "monster": [13, 5]})
        mem.tile_word.assert_called_with(8, 10, 0)
        for record, answer in (("246", [0, 0]), ("247", [1, 0]), ("244", [2, 0]), ("245", [3, 90])):
            with mock.patch.object(h3map.h3lod, "label", lambda _, r=record: f"[GENRLTXT:{r}]"):
                told = {**popup, "texts": ["5 Archangels", "for 90 gold"]}
                table = tomllib.loads(h3map.popup_toml(mem, told, 300))["popup"][0]
            self.assertEqual(table["answer"], answer)
        with (mock.patch.object(h3map.h3lod, "label", lambda _: "[GENRLTXT:1]"),
              self.assertRaises(RuntimeError)):
            h3map.popup_toml(mem, {**popup, "texts": ["a", "b"]}, 300)
        names = h3map.ids_from("HOTRAITS.TXT", 2)
        mem.tile_word.return_value = {"word": 9, "class": 34, "hero": 9}
        mem.hero.return_value = {"slots": [[0, 10], [-1, 0], [13, 2]] + [[-1, 0]] * 4,
                                 "primary": [1, 2, 3, 4], "name": names[9], "owner": 1}
        mem.hero_record.return_value = 0
        mem.read.side_effect = lambda _, n: bytes([20, 0])[:n]
        shown = {"of": "hero", "cell": [5, 4], "texts": [], "ids": [2000, 2003], "stacks": [13, 13],
                 "bonuses": [1, -1]}
        for level, counts in ((-1, [10, 2]), (2, [0, 0])):
            mem.i32.return_value = level
            table = tomllib.loads(h3map.popup_toml(mem, shown, 700))["popup"][0]
            told, window = table["hero"], table["hero"]["window"]
            self.assertEqual((told["level"], told["owner"], told["mana"]), (2, 1, 20))
            self.assertEqual(window["army"][:3], [[13, counts[0]], [13, counts[1]], [-1, 0]])
            self.assertEqual((window["morale"], window["luck"]), (1, -1))
        table = tomllib.loads(h3map.popup_toml(mem, {**shown, "ids": [2000]}, 700))["popup"][0]
        self.assertEqual((table["hero"]["level"], table["hero"]["window"]["morale"]), (1, 0))

    def test_a_battle_s_seed_asks_a_battle(self):
        # E24 L4: `battle_seed`, the generator seeded again at a battle's result window.
        entry = {"id": "s", "situation": "x", "ms": 10, "battle": "auto"}
        self.assertIsNone(h3map.battle_seed(entry))
        self.assertEqual(h3map.battle_seed({**entry, "battle_seed": 7}), 7)
        h3map.sequence_inputs({**entry, "battle_seed": 7})
        for bad in ({"battle_seed": True}, {"battle_seed": -1}, {"battle_seed": "7"},
                    {"battle_seed": 7, "battle": []}):
            with self.assertRaises(ValueError, msg=bad):
                h3map.battle_seed({**entry, **bad})

    def test_the_right_button_is_an_input_as_the_left(self):
        # E24 M6 T5e: `rpress` and `rrelease`, a release only once pressed.
        entry = {"id": "s", "situation": "x", "ms": 10}
        _, inputs = h3map.sequence_inputs({**entry, "inputs": [
            {"at": 5, "rpress": [340, 148]}, {"at": 6, "rrelease": [340, 148]}]})
        self.assertEqual(inputs, {5: [("rpress", [340, 148])], 6: [("rrelease", [340, 148])]})
        for bad in [[{"at": 5, "rrelease": [1, 1]}],
                    [{"at": 5, "rpress": [1, 1]}, {"at": 6, "rpress": [1, 1]}],
                    [{"at": 5, "rpress": [900, 1]}]]:
            with self.assertRaises(ValueError, msg=bad):
                h3map.sequence_inputs({**entry, "inputs": bad})


if __name__ == "__main__":
    unittest.main()
