import unittest
from u10_supplement_run import plan, equal_rows, image_budget_ok

class Tests(unittest.TestCase):
    def test_plan(self):
        self.assertEqual(len(list(plan(5))), 60)
        self.assertEqual(list(plan(5))[0][:3], ("long", 1, 1))
        self.assertEqual(list(plan(5))[2][3], "ghostty")
        self.assertGreater(list(plan(5))[0][5], 32)
        self.assertGreater(list(plan(5))[10][6], 5)

    def test_equal_rows(self):
        self.assertEqual(equal_rows([131, 131]), 131)
        with self.assertRaises(ValueError):
            equal_rows([131, 130])

    def test_budget(self):
        self.assertTrue(image_budget_ok(10, 4_000_000_000))
        self.assertFalse(image_budget_ok(100, 4_000_000_000))

