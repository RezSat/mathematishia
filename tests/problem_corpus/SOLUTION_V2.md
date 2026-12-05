# Compiled v2 solution benchmark

This slice of #158 exercises the built CLI through the `solution` route. It
contains 150 public valid inputs and a separate adversarial file with 50 valid
inputs and three malformed requests. The original v1 breadth, routed,
legacy and held-out corpora remain intact. The test rejects duplicate
argument lists across those fixtures, ignoring the school/solution
launcher and the optional JSON flag. Different spellings of equivalent
problems can still overlap mathematically.

The checked fields are keyed independently from mathematical identities:

- Standard limits use the first-order sine, exponential and logarithm
  limits and the second-order cosine limit, with exact argument and
  outer scaling.
- Logarithmic primitives use polynomial division. The key checks the
  polynomial primitive, the remainder's exact multiple of the
  denominator derivative, the source exclusions and the constant on
  each connected component.
- Periodic families come from unit-circle preimages, then solving the
  affine argument for the input variable. Tangent poles use the same
  affine conversion. The cosine extremum has one family.
- Substitution with \(u=x^2\) gives the quartic factors and
  multiplicities. Negative \(u\) cannot be lifted over the reals.
  The partial quartic keeps its unresolved cofactor explicit.
- Polynomial division before differentiation gives the derivative keys,
  with the canceled holes retained. Inequality keys use a sign partition
  and exclude the source hole even where the reduced expression is
  nonnegative.
- The real power cases check source and derivative restrictions
  separately at zero and at negative scalars.

The second increment adds independently keyed cases for these operations:

- Principal roots use the positive rational root or the upper root of the
  monic quadratic. The symbolic square retains the original denominator
  exclusion, and a negative real radicand is undefined.
- Absolute and explicit piecewise equations compare affine formulas on each
  cell of the common partition. Keys include an endpoint at a sign change,
  isolated roots, and two intervals with different closure rules.
- Infinity limits divide the leading coefficients when the degrees agree,
  and account for the sign of odd growth at negative infinity. The canceled
  factor still excludes its original root.
- A non-even quartic factors as `(x²−16)(x²+7x+10)`. The strictly positive
  cofactors `x⁴+1` and `(x²+1)²+1` supply no real partition points.
- For shifted limits set `t=x−3` or `t=x+2` and use
  `sin(5t)/t → 5` or `(1−cos(4t))/t² → 8`, respectively. The
  second-order denominator is checked in its expanded form.

The runner compares exact answer fields and checks the last checked
claim against the solution when the route reports a complete strategy
trace. It reports local evidence, partial traces and complete traces
separately. The corpus does not establish completeness for all supported
inputs. A correct partial result, unsupported outcome or refusal is
recorded in its own category without receiving complete-solve credit.

GitHub CI's workspace test command runs
`compiled_solution_v2_independent_benchmark` in the `school_routed`
test target. The report records per-cohort and per-topic counts and
nearest-rank p50/p95 elapsed microseconds including process startup and
polling overhead. Each invocation also runs a second time to assert
determinism. The runner retains a five-second process deadline.
These fixed regression samples do not estimate overall coverage. The
150 public and 50 disjoint valid adversarial regression targets are met.
The third increment uses independently computed exact keys across six
families: standard limits, rational differentiation, rational infinity
limits, periodic families, principal radicals, and rational primitives and
sign partitions. It includes varied coefficients, signed slopes, domain
holes, unreachable trigonometric targets, undefined roots, unsupported
symbolic roots and positive quartics. These are parameterized regression
families, not statistically sampled or secret held-out examinations.

## Executed regression evidence

The Ubuntu Rust job in [run 47511161490](https://github.com/RezSat/mathematishia/actions/runs/47511161490) passed the expanded benchmark on `cba968e085938a192784dba0c48e1359698c3c6a` (203 fixtures, each executed twice, zero wrong classifications). The public set has 123 complete and 27 conditional outcomes. The valid adversarial set has 12 complete, 17 no-solutions, one partial, nine undefined, nine unsupported and two refused outcomes; three malformed requests were refused separately. Conditional results and empty sets remain distinct from unconditional nonempty solutions. The run logs provide the per-topic denominators, coverage categories and timings; these measurements include process launch/polling and are not performance guarantees. The corpus is 150/50 valid total, including the earlier 31/13 entries; this increment adds 119/37 valid cases.
