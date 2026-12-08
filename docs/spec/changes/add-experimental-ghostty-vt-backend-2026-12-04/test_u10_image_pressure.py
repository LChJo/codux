import unittest
from u10_image_pressure import validate_eviction, verify_stores

class Tests(unittest.TestCase):
    def test_eviction_requires_exact_current_ids_and_sizes(self):
        validate_eviction({"2": 3000000, "3": 3000000, "4": 3000000}, 1)
        with self.assertRaises(AssertionError):
            validate_eviction({"1": 3000000, "3": 3000000, "4": 3000000}, 1)
        with self.assertRaises(AssertionError):
            validate_eviction({"6": 3000000, "7": 3000000, "8": 1}, 5)

    def test_verify_stores_checks_alt_before_leaving(self):
        class Native:
            def __init__(self):
                self.alt = True
            def sizes(self, term, ids):
                return {str(i): 3000000 for i in ([6,7,8] if self.alt else [2,3,4])}
            def feed(self, term, data):
                assert data == b"\x1b[?1049l"
                self.alt = False
        native = Native()
        verify_stores(native, 1)
        self.assertFalse(native.alt)
