import unittest

import mathematishia as m


class SequenceTests(unittest.TestCase):
    def test_exact_prefix_and_empty_prefix(self):
        self.assertEqual(
            m.sequence("geometric", "8", "-1/2", "5"),
            {
                "schema_version": 1,
                "kind": "geometric",
                "terms": 5,
                "last_term": "1/2",
                "sum": "11/2",
            },
        )
        self.assertEqual(m.sequence("arithmetic", "3", "2", "10")["sum"], "120")
        self.assertIsNone(m.sequence("geometric", "2", "0", "0")["last_term"])

    def test_inverse_parameter_outcomes_and_limits(self):
        self.assertEqual(m.sequence("ratio", "8", "-4")["value"], "-1/2")
        self.assertEqual(m.sequence("ratio", "0", "0")["status"], "any_rational")
        self.assertEqual(m.sequence("ratio", "0", "1")["status"], "no_solution")
        self.assertEqual(m.sequence("difference", "3", "10", "21")["value"], "2")
        with self.assertRaises(m.MathSyntaxError):
            m.sequence("difference", "3", "0", "21")
        with self.assertRaises(m.UnsupportedMathematicsError):
            m.sequence("arithmetic", "3", "2", "129")
