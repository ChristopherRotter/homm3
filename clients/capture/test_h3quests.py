"""Checks of h3quests.py's parts that need no game, no Wine and no display (E24 L9;
docs/epics/E24-design-last.md §9.94). From clients/capture/: `python3 -m unittest test_h3quests`
(numpy, as the harness)."""

import struct
import tempfile
import tomllib
import unittest
from pathlib import Path
from unittest import mock

import h3mem
import h3quests

ENTRY = {"id": "x", "situation": "s", "from": "panel", "step": "up", "differing": 0}


class Memory:
    """The original's memory as `write_words` reads and writes it: one hut (record 0x5000, its
    quest 0x6000) at (5, 5) and one guard (record 0x5100, 0x6100) at (7, 5)."""

    def __init__(self):
        self.words = {0x5000: 0x6000, 0x5100: 0x6100}
        self.written = {}

    def u32(self, address):
        return self.words[address]

    def write_bytes(self, address, data):
        self.written[address] = data


class QuestLogSet(unittest.TestCase):
    """The recordings' list, the engine's draws written and what drawn.txt keeps."""

    def test_the_set_holds_its_recordings_and_refuses_an_unknown_input(self):
        entries = h3quests.entries()
        self.assertEqual(len({e["id"] for e in entries}), len(entries))
        self.assertTrue(all(e.get("closed") or e["differing"] == 0 for e in entries))
        for e in entries:
            sit = tomllib.loads((h3quests.QUESTS / f"{e['situation']}.toml").read_text())
            self.assertEqual(sit["view"], [0, 0, 0])
        self.assertEqual(len(h3quests.entries("few")), 1)
        for bad in ({"inputs": ["fly:1"]}, {"inputs": ["click"]}, {"inputs": ["key:f1"]},
                    {"inputs": ["release:1"]}, {"from": "town"}, {"from": "hero"},
                    {"pointer": "gone"}, {"closd": True}):
            with mock.patch.object(h3quests.tomllib, "loads",
                                   return_value={"log": [{**ENTRY, **bad}]}):
                with self.assertRaises(ValueError, msg=str(bad)):
                    h3quests.entries()
        with self.assertRaises(SystemExit):
            h3quests.entries("no such recording")

    def test_every_recording_is_kept_and_written_as_read(self):
        kept = h3quests.kept_digests()
        self.assertEqual(set(kept), {e["id"] for e in h3quests.entries()})
        with tempfile.TemporaryDirectory() as tmp:
            text = (h3quests.QUESTS / "drawn.txt").read_text()
            with mock.patch.object(h3quests, "QUESTS", Path(tmp)):
                self.assertEqual(h3quests.kept_digests(), {})
                h3quests.write_digests(kept)
                self.assertEqual((Path(tmp) / "drawn.txt").read_text(), text)

    def test_the_engine_s_draws_go_into_the_original_s_quests(self):
        words = h3quests.words_of(["quest 5 5 2 47", "quest 7 5 1 -", "first 0 of 2"])
        self.assertEqual(words, {(5, 5): (2, 47), (7, 5): (1, None)})
        found = {(5, 5): (0x5000, 83), (7, 5): (0x5100, 215)}
        with mock.patch.object(h3quests, "records", return_value=found):
            mem = Memory()
            h3quests.write_words(mem, words, False)
            self.assertEqual(mem.written, {
                0x6000 + h3mem.QUEST_VARIANT: struct.pack("<i", 2),
                0x5000 + h3quests.SEER: bytes([47]),
                0x6100 + h3mem.QUEST_VARIANT: struct.pack("<i", 1)})
            mem = Memory()
            h3quests.write_words(mem, {}, True)
            self.assertEqual(mem.written, {at + h3quests.DEADLINE: struct.pack("<i", 0)
                                           for at in (0x6000, 0x6100)})
            # A guard has no seer: the lines are of another map.
            with self.assertRaises(RuntimeError):
                h3quests.write_words(Memory(), {(7, 5): (0, 3)}, False)


if __name__ == "__main__":
    unittest.main()
