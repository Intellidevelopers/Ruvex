import unittest

from api.blueprints.core.estimates import estimate


class EstimateTests(unittest.TestCase):
    def test_rounds_half_up(self):
        self.assertEqual(estimate("1.5", "10.01"), "15.02")

    def test_rejects_invalid_inputs(self):
        for value in ("", "-1", "Infinity", "NaN"):
            with self.subTest(value=value), self.assertRaises(ValueError):
                estimate(value, "10")
