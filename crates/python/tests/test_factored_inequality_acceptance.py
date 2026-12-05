import unittest
from fractions import Fraction

import mathematishia as math


def bound(description):
    value = description.get("value")
    if value is None:
        return description["kind"]
    if value["kind"] == "algebraic":
        return value["branch"]
    rational = value["value"]
    return Fraction(int(rational["numerator"]), int(rational["denominator"]))


class FactoredInequalityAcceptanceTests(unittest.TestCase):
    def intervals(self, relation):
        claim = math.school("inequality", relation, "x")
        self.assertEqual(claim["method"], "inequality.factored_sign_chart")
        self.assertEqual(claim["status"], "complete")
        return [
            (bound(row["lower"]), bound(row["upper"]), row["lower_closed"], row["upper_closed"])
            for row in claim["answer"]
        ]

    def test_algebraic_endpoints_remain_exact(self):
        self.assertEqual(
            self.intervals("(x^2-2)*(x-3)<=0"),
            [("negative_infinity", "lower_real", False, True), ("upper_real", 3, True, True)],
        )

    def test_even_multiplicity_exclusion_and_removable_hole(self):
        self.assertEqual(
            self.intervals("(x-1)^4*(x+2)>0"),
            [(-2, 1, False, False), (1, "positive_infinity", False, False)],
        )
        self.assertEqual(
            self.intervals("(x^2-1)/(x-1)>=0"),
            [(-1, 1, True, False), (1, "positive_infinity", False, False)],
        )
