import unittest
from fractions import Fraction

import mathematishia as m


def rational(value):
    return Fraction(int(value["numerator"]), int(value["denominator"]))


class UnifiedSolutionTests(unittest.TestCase):
    def solution(self, *args):
        result = m.solution(*args)
        self.assertEqual(result["schema_version"], 2)
        self.assertEqual(result["kind"], "checked_solution")
        self.assertEqual(result, m.solution(*args))
        return result

    def test_polynomial_steps(self):
        result = self.solution("natural", "solve x^4-5x^2+4=0")
        self.assertEqual(result["outcome"]["status"], "complete")
        self.assertEqual(
            [(rational(r["root"]["value"]), r["multiplicity"])
             for r in result["outcome"]["answer"]],
            [(-2, 1), (-1, 1), (1, 1), (2, 1)],
        )
        teaching = result["teaching"]
        self.assertEqual(teaching["coverage"], "complete_trace")
        self.assertEqual(teaching["steps"][0]["claim"]["power"], 2)
        self.assertEqual(
            [rational(c) for c in teaching["steps"][0]["claim"]["reduced"]],
            [4, -5, 1],
        )
        self.assertEqual(teaching["steps"][-1]["claim"]["solutions"], result["outcome"]["answer"])
        partial = self.solution("solve", "x^4-3=0", "x", "R")
        self.assertEqual(partial["outcome"]["status"], "partial")
        self.assertNotEqual(partial["teaching"]["coverage"], "complete_trace")

    def test_rational_derivative_keeps_exclusions(self):
        result = self.solution("differentiate", "(x^2-1)/(x-1)", "x")
        self.assertEqual(result["outcome"]["status"], "conditional")
        self.assertEqual(result["outcome"]["answer"]["expression"], {"kind": "integer", "value": "1"})
        self.assertTrue(result["restrictions"])
        self.assertEqual(result["teaching"]["coverage"], "complete_trace")
        last = result["teaching"]["steps"][-1]["claim"]
        self.assertEqual(last["after"], result["outcome"]["answer"])
        self.assertEqual([rational(c) for c in last["value"]["excluded_zero_sets"][0]], [-1, 1])

    def test_natural_notation(self):
        root = self.solution("natural", "sqrt(2)")
        self.assertEqual(root["outcome"]["answer"]["branch"], "upper_real")
        self.assertEqual([rational(c) for c in root["outcome"]["answer"]["minimal_polynomial"]], [-2, 0, 1])
        periodic = self.solution("natural", "solve sin(2x)=1/2")
        self.assertEqual(
            {(rational(f["offset_pi"]), rational(f["period_pi"])) for f in periodic["outcome"]["answer"]},
            {(Fraction(1, 12), Fraction(1)), (Fraction(5, 12), Fraction(1))},
        )
        limit = self.solution("natural", "limit sin(3x)/x at 0")
        self.assertEqual(rational(limit["outcome"]["answer"]["value"]), 3)

    def test_real_power_contract(self):
        result = self.solution("natural", "differentiate x^x")
        self.assertEqual(result["outcome"]["status"], "conditional")
        self.assertEqual(result["request"]["branch"], "positive_base")
        self.assertTrue(result["evidence"]["cancelled_self_power"])
        self.assertIn("positive", [r["requirement"]["kind"] for r in result["restrictions"]["source"]])
        x = {"kind": "symbol", "name": "x"}
        derivative = result["outcome"]["answer"]
        self.assertEqual(derivative["kind"], "mul")
        self.assertIn({"kind": "pow", "base": x, "exponent": x}, derivative["children"])
        sqrt = self.solution("natural", "differentiate sqrt(x)")
        self.assertEqual(sqrt["request"]["branch"], "even_denominator")
        self.assertIn("nonnegative", [r["requirement"]["kind"] for r in sqrt["restrictions"]["source"]])
        self.assertIn("positive", [r["requirement"]["kind"] for r in sqrt["restrictions"]["derivative"]])

    def test_logarithmic_calculus(self):
        derivative = self.solution("natural", "differentiate ln(abs(x))")
        self.assertEqual(derivative["outcome"]["status"], "conditional")
        self.assertTrue(derivative["restrictions"])
        integral = self.solution("integrate", "(5*x+3)/(x-7)", "x")
        self.assertEqual(integral["method"], "calculus.integrate_real_logarithmic")
        self.assertEqual(integral["outcome"]["status"], "conditional")
        self.assertEqual(rational(integral["evidence"]["log_scale"]), 38)
        self.assertEqual(integral["evidence"]["constant_scope"], "one_arbitrary_constant_per_connected_component")
        self.assertTrue(integral["restrictions"])
        self.assertNotEqual(integral["teaching"]["coverage"], "complete_trace")

    def test_checked_partial_fractions(self):
        result = self.solution("integrate", "(2*x+3)/(x^2-1)", "x")
        self.assertEqual(result["method"], "calculus.integrate_real_partial_fractions")
        self.assertEqual(result["outcome"]["status"], "conditional")
        self.assertEqual(
            [(rational(t["pole"]), rational(t["residue"])) for t in result["evidence"]["terms"]],
            [(-1, Fraction(-1, 2)), (1, Fraction(5, 2))],
        )
        self.assertEqual(
            result["evidence"]["constant_scope"],
            "one_arbitrary_constant_per_connected_component",
        )
        self.assertTrue(result["restrictions"])

    def test_checked_repeated_pole(self):
        result = self.solution("integrate", "1/(x-2)^2", "x")
        self.assertEqual(result["method"], "calculus.integrate_real_repeated_pole")
        self.assertEqual(result["outcome"]["status"], "conditional")
        self.assertEqual(rational(result["evidence"]["pole"]), 2)
        self.assertEqual(rational(result["evidence"]["log_residue"]), 0)
        self.assertEqual(rational(result["evidence"]["double_residue"]), 1)
        self.assertEqual(
            result["evidence"]["constant_scope"],
            "one_arbitrary_constant_per_connected_component",
        )
        self.assertTrue(result["restrictions"])
