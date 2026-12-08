import unittest

from ledger import Ledger, budget


class LedgerTests(unittest.TestCase):
    def test_budget(self):
        self.assertEqual(budget(500, 65535), 66034)
        self.assertEqual(budget(2000, 573), 2572)
        self.assertEqual(budget(0, 573), 0)

    def test_tail_and_physical_mapping(self):
        l = Ledger(4, 500)
        for _ in range(600):
            l.advance()
        self.assertEqual((l.produced, l.start, l.count), (597, 97, 500))
        self.assertEqual(l.physical(0, 597), 97)
        self.assertEqual(l.physical(499, 500), 499)
        self.assertEqual(l.physical(500, 500), 500)
        with self.assertRaises(ValueError):
            l.physical(0, 499)
        with self.assertRaises(ValueError):
            l.physical(504, 500)
        with self.assertRaises(ValueError):
            l.physical(-1, 500)

    def test_offsets_overscan_and_input(self):
        l = Ledger(4, 5)
        for _ in range(12):
            l.advance()
        self.assertEqual(list(l.window(0, 2)), list(range(3, 9)))
        self.assertEqual(list(l.window(50, 2)), list(range(6)))
        self.assertEqual(list(l.window(2, 1)), list(range(2, 8)))
        self.assertEqual(l.active_input(8, 79, 80), (79, 3))
        with self.assertRaises(ValueError):
            l.active_input(0, 0, 8)

    def test_watermark_never_rewinds(self):
        l = Ledger(4, 500)
        for _ in range(600):
            l.advance()
        l.set_limit(200)
        l.set_limit(500)
        self.assertEqual((l.start, l.count), (397, 200))
        l.advance()
        self.assertEqual((l.start, l.count), (397, 201))
        l.set_limit(0)
        for _ in range(20):
            l.advance()
        l.set_limit(500)
        self.assertEqual(l.count, 0)
        l.advance()
        self.assertEqual(l.count, 1)
        l.clear_history()
        self.assertEqual(l.count, 0)
        l.advance()
        self.assertEqual(l.count, 1)

    def test_selection_ranges(self):
        l = Ledger(4, 5)
        for _ in range(12):
            l.advance()
        self.assertEqual(list(l.selection((3, 5), (5, 2), 80)),
                         [(3, 5, 80), (4, 0, 80), (5, 0, 3)])
        self.assertEqual(list(l.selection((0, 5), (0, 6), 80)), [(0, 5, 7)])
        with self.assertRaises(ValueError):
            list(l.selection((-1, 0), (0, 2), 80))


if __name__ == '__main__':
    unittest.main(verbosity=2)
