# Internal algorithm catalog

Pinned 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50. Machine-readable module catalog in internal_algorithm_catalog.json. Selected algorithm execution-path review below. IDs link to capability inventory; all other modules are declaration-indexed, not fully traced.

## EQ-POLYNOMIAL / EQ-SOURCE
polynomial_equation_dispatch.rs L161–241: construct source operands in chosen domain; degree>2 partial complex root search; use factors as hints; certify against source; verify solution set; compare with search; retain evidence. Verifier reconstructs source, checks certificate and optional factor evidence, does not invoke dispatcher. solution_certificates.rs L378–461: recompute rational residual, exact divide hints, add small factors, classify, reject omitted degree 1/2 cofactor. Shared classify/conversion is a common-mode risk. Pattern power cap 4 at L241.

## ROOT-STURM
real_root_isolation.rs L225–354: bound polynomial, obtain Sturm variations, depth-first dyadic splits avoiding exact root endpoints, discard zero-count subintervals, admit count=1 and target width with strict separation, verify enclosing count and independently count one root per bracket. Budget charge and exact arithmetic bound search; finite resources may refuse. Verifier does not replay subdivision. Square-free restriction, exact source admission and Sturm input validation must remain.

## INEQ-RATIONAL
inequalities.rs L611–724: verifier reconstructs critical points with build(..., true), computes signs from positive infinity right-to-left via leading sign and odd multiplicity, checks open cells and exact endpoint inclusion, excludes holes. Generator uses build and calls verifier; shared build means common-mode endpoint/critical-point errors require separate oracle. Both source operands converted before subtraction.

## ALG-FACTOR-FP
finite_field_factorization.rs L133–205: recursive bounded divisor enumeration; sort factors, explicit unresolved; checker rejects zero/foreign modulus/nonmonic/duplicate/zero multiplicity, multiplies all factors incl unresolved and checks irreducibility of certified factors. Search may be exponential in degree and p; no measured complexity claim.

## ALG-GROEBNER
groebner.rs L577–649: build with work limits; verify both ideal inclusions and final S-pairs without generation loop; domain-expression wrapper converts or refuses restrictions; membership verifies basis, ordered reduction, checked remainder, zero iff member. Nonzero remainder only establishes nonmembership for verified basis.

## CALC-INT-PF
partial_fractions.rs L300–397: require D degree 2, derive pole r=-b/(2a), verify D=aL², quotient/remainder, c=slope/a, d=rem(r)/a, integrate quotient with zero constant, build P+c log|L|-d/L. Verifier source/variable, exact numerator and denominator, zero constant, candidate expression, D=aL², N=P'D+a(cL+d). No general repeated-factor order or arbitrary irreducible denominator support.

## CALC-INT-ANALYTIC
integration_dispatch.rs L444–493: admit source, split top-level sum, cap term count, dispatch each term, reconstruct and add DomainExpression primitives, check expression, verify each certificate and exact recomposition. Definite route exact polynomial with rational endpoints only.

## TRIG-PERIODIC
trigonometry.rs L619–740: admit, detect outside unit range, search principal angle from typed special ticks/12, construct one or two affine families, reduce zero cases to period pi, tangent poles explicit; verifier checks source, principal allowed tick and exact value, period and family count via monotonic intervals/reflection. No generic asin/acos/atan exact representation.

## SEQ-EXACT
polynomial.rs L128–285: cap n<=128, recover arithmetic difference or first-pair ratio; iterate defining recurrence O(n) scalar operations plus arithmetic bit costs, verify by closed form under budget. n=0 last_term=None, sum=0. Index zero refuses parameter recovery.

## LIN-VECTOR
exact_matrix.rs L92–165: checked nonempty bounded rational coordinates, dot products and each partial sum checked under WorkBudget and context. Checker subtracts exact products in reverse, tests zero residual; common checked_products helper merits independent tests. No unbounded allocation/geometry completeness claim.

## ANA-RADICAL
analytic_semantics.rs L1125–1205: derive requirements, refuted => undefined; factor literal or symbolic sqrt(square)=>abs(base) preserving conditions; otherwise unsupported. Verify requirements/source, exact squared identity/positive branch and square-freeness independent of factor extraction. Symbolic case check bound and preserved conditions. General nested radicals excluded.
