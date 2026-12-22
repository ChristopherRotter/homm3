"""Checks of h3altar.py's parts that need no game, no Wine and no display (E24 M6 T6f;
docs/epics/E24-design-m6.md §6.43 to §6.45). From clients/capture/: `python3 -m unittest
test_h3altar` (numpy, as the harness)."""

import tempfile
import unittest
from pathlib import Path
from unittest import mock

import numpy as np

import h3altar
import h3map
import h3mem

ENTRY = {"id": "x", "situation": "s", "step": "up", "inputs": ["click:done", "shot"],
         "differing": 0}


class AltarSet(unittest.TestCase):
    """The recordings' list, the inputs' split into shots and what drawn.txt keeps."""

    def test_the_set_holds_its_recordings_and_refuses_an_unknown_input(self):
        entries = h3altar.altar_entries()
        self.assertEqual(len(entries), 32)
        self.assertEqual(sum(len(h3altar.altar_shots(e)) for e in entries), 201)
        self.assertEqual(len({e["id"] for e in entries}), len(entries))
        self.assertTrue(all(e["differing"] == 0 for e in entries))
        self.assertEqual(len(h3altar.altar_entries("level-up")), 1)
        for bad in ({"inputs": ["fly:1", "shot"]}, {"inputs": ["click", "shot"]},
                    {"inputs": ["click:nowhere", "shot"]}, {"inputs": ["key:f1", "shot"]},
                    {"inputs": ["shot:done"]}, {"inputs": ["click:done"]}, {"inputs": []},
                    {"step": "north"}, {"closed": True}):
            with mock.patch.object(h3altar.tomllib, "loads",
                                   return_value={"window": [{**ENTRY, **bad}]}):
                with self.assertRaises(ValueError, msg=str(bad)):
                    h3altar.altar_entries()
        with self.assertRaises(SystemExit):
            h3altar.altar_entries("no such recording")

    def test_every_recording_is_kept_and_written_as_read(self):
        kept = h3altar.altar_kept()
        entries = {e["id"]: e for e in h3altar.altar_entries()}
        self.assertEqual(set(kept), set(entries))
        for ident, k in kept.items():
            self.assertEqual(len(k["shots"]), len(h3altar.altar_shots(entries[ident])), ident)
            self.assertEqual(k["corner"], [100, 3])
        with tempfile.TemporaryDirectory() as tmp:
            text = (h3altar.ALTAR / "drawn.txt").read_text()
            with mock.patch.object(h3altar, "ALTAR", Path(tmp)):
                self.assertEqual(h3altar.altar_kept(), {})
                h3altar.write_altar_kept(kept)
                self.assertEqual((Path(tmp) / "drawn.txt").read_text(), text)

    def test_a_shot_takes_the_inputs_before_it(self):
        entry = {"inputs": ["click:done", "look", "press:max", "shot", "release", "look"]}
        park = ("park", "hover:{},{}".format(*h3map.CREATURE_PARK))
        self.assertEqual(h3altar.altar_shots(entry), [
            [("input", "click:done")],
            [("input", "click:done"), ("input", "press:max"), park],
            [("input", "click:done"), ("input", "press:max"), park, ("input", "release")]])


class AltarFacts(unittest.TestCase):
    """The original's lines, a spot's point and one shot's comparison."""

    HERO = {"worn": {h3mem.ARTIFACT_SLOTS[0]: 19}, "backpack": [12, 49],
            "slots": [(56, 10), (-1, 0)], "experience": 7007, "hero_level": 2}

    def mem(self, screen=None, level_up=None):
        mem = mock.Mock()
        mem.altar.return_value = screen and {
            "screen": screen, "total": 5, "held": -1, "selected": 1, "most": 20,
            "places": [{"place": 0, "artifact": 7}], "amounts": [3, 0]}
        mem.dialog_items.return_value = [{"id": 258, "text": "Exit"},
                                         {"id": 248, "box": (330, 482, 138, 16)}]
        mem.hero.return_value = self.HERO
        mem.level_up_box.return_value = level_up
        return mem

    def test_the_facts_of_each_screen_and_under_a_level_up(self):
        hero = ["artifacts 0:19", "bag 12 49", "army 0:56:10"]
        self.assertEqual(h3altar.altar_facts(self.mem("creatures"), 3), [
            "altar creatures total 5 held -1 selected 1 most 20 status Exit", "places 0:7",
            "amounts 3 0", *hero, "experience 7007 level 2"])
        self.assertEqual(h3altar.altar_facts(self.mem("artifacts"), 3)[:3], [
            "altar artifacts total 5 held -1 selected - most 20 status Exit", "places 0:7",
            "amounts"])
        self.assertEqual(h3altar.altar_facts(self.mem(level_up={"level": 2}), 3),
                         [*hero, "experience 7007 level -"])
        self.assertEqual(h3altar.altar_level_up(
            {"level": 2, "pictures": [(0, 0), (0, 3), (0, 1), (0, 2)], "offers": [40, -1]}),
            "2:3:40,-1")

    def test_a_spot_s_point(self):
        mem = self.mem()
        self.assertEqual(h3altar.altar_point(mem, (100, 3), "bar-left"), (338, 490))
        self.assertEqual(h3altar.altar_point(mem, (100, 3), "bar-right"), (460, 490))
        self.assertEqual(h3altar.altar_point(mem, (100, 3), "10,-20"), (110, -17))
        with mock.patch.object(h3altar.h3adv, "item_centre", side_effect=lambda _, i: i):
            self.assertEqual(h3altar.altar_point(mem, (100, 3), "worn:2"), 106)
            self.assertEqual(h3altar.altar_point(mem, (100, 3), "done"), 257)

    def test_a_shot_is_the_same_by_its_pixels_boxes_lines_and_cursor(self):
        boxes = [[10, 10, 20, 20]]
        lines = ["command x", "altar artifacts", "artifacts 0:19", "bag", "army",
                 "experience 0 level 1", "cursor artifact 7"]
        facts = lines[1:-1]
        cap = np.zeros((600, 800), dtype=np.uint16)
        shot = {"cap": cap, "boxes": boxes, "pointer": None, "facts": facts,
                "cursor": (h3map.HELD_CURSOR_TYPE, 7)}

        def compared(**changed):
            with mock.patch.object(h3altar, "altar_ours", return_value=(boxes, lines)), \
                    mock.patch.object(h3altar.h3cap, "png565", return_value=cap.copy()):
                same, (digest, *_), text = h3altar.altar_compared(
                    ENTRY, [], {**shot, **changed}, (100, 3), [], Path("x.png"))
            self.assertEqual(len(digest), 16)
            return same, text

        self.assertEqual(compared(), (True, "0 differing, boxes [[10, 10, 20, 20]]"))
        other = cap.copy()
        other[15, 15] = 1
        self.assertFalse(compared(cap=other)[0])
        self.assertTrue(compared(cap=other, pointer=(15, 15))[0])
        self.assertIn("(15, 15) to (15, 15)", compared(cap=other)[1])
        self.assertFalse(compared(boxes=[[10, 10, 20, 21]])[0])
        self.assertIn("ours 'bag'", compared(facts=[*facts[:2], "bag 1", *facts[3:]])[1])
        self.assertIn("lines", compared(facts=facts[1:])[1])
        self.assertIn("cursor default", compared(cursor=(0, 0))[1])


if __name__ == "__main__":
    unittest.main()
