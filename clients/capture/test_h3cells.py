"""The scenery's cells (h3cells.py) on made masks and lines: no original data."""
import unittest

import h3cells


class Cells(unittest.TestCase):
    def test_the_two_masks_union_from_the_anchor(self):
        # The colour's anchor (the game's bit 47: byte 5, bit 7) and the cell above it (byte 4),
        # the shadow's cell left of the anchor.
        msk = bytes([2, 2, 0, 0, 0, 0, 0x80, 0x80, 0, 0, 0, 0, 0, 0x40])
        self.assertEqual(h3cells.cells(msk), 0b1_0000_0011)

    def test_the_scenery_s_lines(self):
        line = "{} 1 0 1 1 {} 0 0 0"
        text = "\r\n".join(["3", line.format("AVLa.def", 119), line.format("AVXb.def", 124),
                            line.format("avlC.def", 199)])
        self.assertEqual(h3cells.scenery(text), {"avla", "avlc"})

    def test_the_table_sorted_with_grouped_bits(self):
        one = bytes([1, 1, 0, 0, 0, 0, 0, 0x80, 0, 0, 0, 0, 0, 0])
        text = h3cells.table({"b": one, "a": one})
        self.assertIn("[(&str, u64); 2]", text)
        self.assertTrue(text.endswith('    ("a", 0x0000_0000_0001),\n'
                                      '    ("b", 0x0000_0000_0001),\n];\n'))


if __name__ == "__main__":
    unittest.main()
