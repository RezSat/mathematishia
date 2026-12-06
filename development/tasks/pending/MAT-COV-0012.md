# MAT-COV-0012 — Probability and statistics: coverage reconciliation

**Research-required coordinator task; not a worker implementation assignment.** Baseline `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`; verify current main first. Dependencies MAT-AUD-0001 and MAT-RES-0001. Own `development/capability-audit/areas/L.json`; no engine edits.

## Objective and mandatory audit approach
Audit probability and statistical operations without claiming formula coverage. Require normalized distributions, admissible parameters, exact combinatoric keys, sample/population conventions and explicit inference assumptions/tails; approximate quantiles need certified tolerance.

Review the following original requirements individually. For every item record exact source path/symbol and existing tests, actual public routes and domain, independent positive and adversarial evidence, missing requirements, and direct task IDs. Classify separately as implemented-and-verified, implemented-unverified, partial, absent, unsupported-by-design or unknown. No inference of support from research alone.

- Combinatorics.
- Permutations and combinations.
- Conditional probability.
- Bayes' theorem.
- Discrete distributions.
- Continuous distributions.
- Expectation.
- Variance.
- Moments.
- Descriptive statistics.
- Sampling distributions.
- Confidence intervals.
- Hypothesis testing.
- Correlation.
- Regression.
- ANOVA.
- Numerical statistical methods.
- Distribution functions and quantiles.
- Statistical interpretation.
- Statistical visualization.

## Existing research (reuse rather than repeat)
- [12_LINEAR_ALGEBRA.md](../../research/12_LINEAR_ALGEBRA.md)
- [14_PROBABILITY_STATISTICS.md](../../research/14_PROBABILITY_STATISTICS.md)
- [17_NUMERICAL_METHODS.md](../../research/17_NUMERICAL_METHODS.md)
- [37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md](../../research/37_LINEAR_ALGEBRA_GEOMETRY_AND_OPTIMIZATION.md)
- [38_REMAINING_DOMAIN_ALGORITHMS.md](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## Candidate bounded specs to reconcile (area overlap, not asserted complete mapping)
MAT-NUM-0101; MAT-STA-0101; MAT-STA-0102; MAT-STA-0103; MAT-STA-0104; MAT-VIS-0101

## Deliverables and acceptance
Write one machine-readable area result per requirement with audited commit, exact source/test references, independent expected results and actual command outcomes or explicit unavailable status. For every unresolved feature add a narrowly scoped task with theorem/preconditions, representation, verifier, resource limits, negative cases, ownership and dependencies; do not duplicate existing bounded slices. Preserve ALG IDs and cite primary source where theorem remains unsettled. Independent reviewer checks each claim and coverage mapping. Record no parity or completion without evidence; update registry, checkpoint and release map only in reviewed PR.
