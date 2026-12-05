# User-facing exact solving

The CLI dispatches typed parsed equation statements; it does not infer an
operation from a string search. The default variable is `x`; select another
identifier explicitly. Exact finite decimals and selected implicit multiplication are supported.

```console
mathematishia solveauto '2*x+4=10'
mathematishia solveauto 'x^2-2=0'
mathematishia solveauto '(x^2-1)/(x-1)=3'
mathematishia roots 'x^3-2' x
mathematishia integrate 'x^2' x
mathematishia integrate 'x^2' x 0 2
mathematishia integrate 'sin(2*x+1)' x
mathematishia integrate 'x^2+sin(2*x)' x
mathematishia expandall '(x+1)^2'
mathematishia expandall '(x-y)^3' x y
mathematishia evalexact 'sin(0)+cos(0)'
```

- `solveauto` classifies rational-linear equations over Q, uses certified
  exact complex polynomial root sets for higher-degree polynomial equations,
  and exposes an unresolved cofactor when remaining roots cannot be
  constructed. Rational-function equations keep canceled denominator
  exclusions but currently classify **only rational roots**. Those answers
  are explicitly labeled partial over C.
- `roots` returns checked complex zeros of unrestricted polynomials over Q,
  with exact quadratic defining polynomials/branches and multiplicities.
  A result is complete only when no unresolved polynomial factor remains.
  Domain-restricted expressions are refused rather than simplified into
  unrestricted polynomials.
- `integrate` now delegates to the checked integration dispatcher. It supports
  full polynomials over Q and top-level sums of polynomial and rational-multiple
  `sin`, `cos`, `exp` terms with nonzero rational-affine arguments. Every
  term has its own independently checked primitive certificate. The displayed
  primitive fixes the additive constant to zero and retains original domain
  conditions as **unproved requirements**, labeled `conditional`. Exact
  directed definite integration accepts rational bounds and polynomial
  integrands without historical restrictions. Analytic definite integrals,
  mixed-function products, unexpanded multiplied sums, `tan`, `log`,
  nonlinear analytic arguments and general rational integrals remain unsupported.
  Resource exhaustion and unsupported mathematical forms have distinct errors.
- `evalexact` applies up to 16 independently verified analytic
  constant rewrites: `sin(0)`, `cos(0)`, `tan(0)`, `exp(0)`, `log(1)`.
  Rational arithmetic is folded exactly by the expression representation.
  Unresolved expressions return `status: partial`, never an invented value.
- `expandall` uses the checked exact sparse Q[variables] polynomial kernel.
  It handles nested sums, products, and positive integer powers such as
  `(x+1)^2` and `(x-y)^3`. Omit variables to infer them from the
  parsed expression, or provide an explicit ambient ring with
  `expandall '<EXPRESSION>' x y`. The ring is deterministically sorted.
  The command displays the canonical expanded expression, any inherited
  domain conditions, whether its syntax changed, and `complete: true`
  **only after independent polynomial equality verification**. Nonpolynomial
  powers, analytic functions, undeclared symbols and exhausted degree/term/work
  budgets produce typed refusals. Expansion is over exact rational coefficients.
- Legacy `expand` remains distributive-step-only and continues to report
  `distribution_complete` and `polynomial_expansion: not certified`;
  its behavior is intentionally unchanged.

The parser accepts exact integers, rational numbers, finite decimals, and supported implicit multiplication such as `2x`, `2(x+1)` and `(x+1)(x-1)`. Single real comparisons (`<`, `<=`, `>`, `>=`, `≤`, `≥`) are supported by `inequality`, `solve` and `solveauto`; the general expression parser still refuses chained comparisons, `sqrt`, `abs`, and ambiguous identifier juxtaposition. The dedicated `abssolve` adapter admits bounded affine chains. The kernel enforces checked expression, scalar,
degree and work-unit admission limits. Verification records are checked
before the CLI presents results. Conditions are unproved obligations,
not facts established by this tool.

Append `--json` to `solveauto`, `roots`, `expandall`, `integrate`
(indefinite), `limit`, `inequality`, `evalexact`, `diffreal` or `diffexpr`
to receive the kernel's versioned checked result. Exact rational values use
numerator and denominator strings; partial and refusal outcomes have explicit
status fields. Invalid syntax and unsupported request shapes remain typed
CLI errors. A valid mathematical refusal in the JSON result is not a solved
answer. Legacy text output retains its existing format and scope. See the
[schema](../kernel/src/problem_result/README.md).

## Real limits and inequalities

```sh
mathematishia limit '(x^2-1)/(x-1)' x 1
mathematishia limit '1/x' x 0 left
mathematishia inequality '(x-1)/(x+2)<=0' x
mathematishia solveauto 'x^2-4>0'
```

Limits take an exact finite rational point and optional direction `left`, `right` or `two-sided` (default). Finite values, signed infinities and two-sided nonexistence are explicit; `excluded_at_point` records whether the original function is undefined there. Transcendental expressions and limits at infinity remain unsupported.

Inequalities return an exact ordered real interval union with open/closed endpoints and original denominator exclusions. Numerator, denominator and each inherited restriction must have degree at most two after checked rational conversion. Rational endpoints are exact; irrational quadratic endpoints are represented by a minimal polynomial and root branch. Both original operands are checked before subtraction. Comparisons are not silently interpreted as equations; chained comparisons and higher-degree factors are refused.

## Exact Sturm root counts

```sh
mathematishia sturm 'x^2-2' x -2 2
mathematishia sturm 'x^2-2' x 0 2
```

Counts distinct real roots strictly inside a finite rational interval using the
same independently verified Sturm certificate as Python's `sturm_root_count`.
The polynomial must be nonzero, square-free and unrestricted over Q[x],
with ordered non-root endpoints. Nonzero constants have count zero. Exact
decimal or rational endpoints are accepted. The output includes the count,
endpoint sign variations, the Sturm sequence and its endpoint signs.
A repeated factor, even outside the interval, is unsupported. Original
source-domain restrictions (including canceled denominator zeros), root
endpoints and undefined scalars are refused. Degree and work budgets apply.
This is a root count, not root isolation or a list of roots.

## Explicit affine systems, ordered division and root brackets

```sh
mathematishia linsystem x,y 'x+y=3' 'x-y=1'
mathematishia mvdivide x,y 'x*y+1' x y
mathematishia rootbracket 'x^2-2' x 1 2 '1/16' 8
```

- `linsystem` accepts 1 to 16 equations in 1 to 16 explicitly named distinct
  variables. It returns the complete empty, unique or affine-family
  solution set over Q, with vectors in the input variable order.
  For a family, every solution is the particular vector plus a rational
  linear combination of the displayed basis vectors. Non-affine inputs
  and undeclared variables are refused.
- `mvdivide` accepts an explicit ring of up to 16 variables and up to
  32 nonzero polynomial divisors over Q. The kernel uses lexicographic
  monomials in sorted variable-name order, but tries divisors in supplied
  order. Each quotient corresponds to its divisor. The remainder is
  reduced with respect to their leading terms, not necessarily a unique
  normal form. There is no Gröbner basis claim. The default bounded
  multivariate limits include total degree 128 and 2048 distinct terms.
- `rootbracket` accepts a nonzero unrestricted Q[x] polynomial, increasing
  finite rational endpoints, positive rational target width and a nonnegative
  bisection count. An exact endpoint or midpoint root is reported as one
  rational root. Opposite signs certify at least one root in the returned
  open interval; equal nonzero signs remain unresolved. A false
  `precision_met` does not invalidate a sign-change existence certificate.
  No uniqueness or all-root isolation is claimed.

All three commands refuse inherited domain restrictions rather than discard
them, enforce checked kernel resource bounds, and independently verify their
results. They do not use a separate mathematical algorithm or wire schema.

See [CLI and Python capability parity](PARITY.md) for the operation-by-operation scope.

## Certified real-root isolation

```sh
mathematishia isolate 'x^2-2' x 1/32
mathematishia solveauto 'x^2-2=0' --json
```

Isolation returns every distinct real root of an unrestricted nonzero
square-free rational polynomial as an open dyadic interval of at most the
requested rational width. Each interval contains exactly one root; the
midpoint and error bound are exact rational numbers. Repeated factors and
source-domain restrictions are refused. This is stronger than a sign-change
bracket, which certifies existence only.

## Checked algebra, angles and derivations

| CLI | Python | Supported mathematical scope |
| --- | --- | --- |
| `rootsfield` | `solve_polynomial_in_domain` | Unrestricted Q[x], explicit Q/R/C solution domain; checked factors and unresolved cofactors. |
| `groebner`, `idealmember` | `groebner_basis`, `ideal_membership` | Formal rational polynomial ideals; at most 3 variables, 8 generators and 12 basis elements. Lexicographic, not necessarily reduced or monic. |
| `trig`, `trigzeros` | `special_angle`, `trig_zero_examples` | Exact rational multiples of pi, supported unit-circle angles; tangent poles undefined, sine/cosine zero examples partial. |
| `abssolve` | `solve_absolute` | One total real affine absolute-value chain per side, at most 8 layers total; complete closed interval unions. |
| `checkcalculus` | `check_calculus` | Verify rational identities or derivatives with retained exclusions; candidate must cover the source domain. |
| `steps` | `derivation_records`, `derivation_records_json` | Checked linear, derivative and distribution records; source restrictions and actual dependencies. |
| `divisiontrace` | `division_trace_json` | Actual ordered polynomial reduction trace, independently verified against the source. |
| `solvefield` | `problem('solvefield', ...)` | Source-bound rational equations over Q/R/C, complete through quadratic residuals; higher-degree unresolved cofactors remain partial. |
| `natural` | `problem('natural', ...)` | Opt-in special angles and affine absolute-value equations; radicals not yet admitted. |

`rootsfield`, `solvefield`, `natural`, `groebner`, `idealmember`,
`trig`, `trigzeros` and `abssolve` expose the shared checked result schema
through CLI JSON and Python `problem(*args)`. Existing text/typed interfaces
remain available. `steps --json` and `divisiontrace` expose separately
verified version-1 trace envelopes; the legacy division result is still final-only.
The ordered trace records actual reductions and remainder moves over unrestricted
Q-polynomials (at most 8 variables/divisors, degree 32, 64 terms and 128 steps).
It does not claim a unique normal form for arbitrary divisors.

Explicit construction-domain provenance is retained on bound values and
checked in the shared dispatcher and selected calculus, substitution and
rewrite paths. Legacy unbound expressions cannot attest a lost construction
domain. The ordinary symbol pi is not silently reinterpreted. Opt-in natural input
supports selected special angles and total affine absolute-value equations. Unrestricted periodic solution families, arbitrary piecewise
or absolute-value expressions, general analytic calculus and universal result
serialization remain unsupported; the bounded school routes below extend this scope.

```sh
mathematishia rootsfield 'x^2-2' x R --json
mathematishia groebner x,y 'x*y-1' 'y^2-1'
mathematishia idealmember x,y 'x-y' 'x*y-1' 'y^2-1'
mathematishia trig sin 1/6
mathematishia abssolve 'abs(abs(x)-2)=1'
mathematishia checkcalculus derivative 'x^2' '2*x' x
mathematishia steps linear '2*x+4=10' x
```


```sh
mathematishia solvefield '(x^2-1)/(x-1)=3' x R --json
mathematishia natural 'sin(pi/6)' --json
mathematishia natural '|2x-5|=7' --json
mathematishia integrate 'x*exp(x)' x --json
mathematishia steps linear '2*x+4=10' x --json
mathematishia divisiontrace x,y 'x^2+x*y+y^2+1' 'x+y' x
```

The polynomial-exponential integral is checked by the identity Q' + aQ = P for P(x) exp(ax+b). The result is a primitive, not yet a complete integration-by-parts teaching trace. General logarithmic primitives remain unsupported.

## Opt-in checked school mathematics

These commands return JSON even without `--json`. Existing commands are unchanged. The new paths construct source-bound expressions before simplification.

```sh
mathematishia naturalv2 'solve: 2x+3=7'
mathematishia school natural 'solve: x^4−5x^2+4=0' x
mathematishia school solve 'x^4-5*x^2+4=0' x R
mathematishia school sqrt 2
mathematishia school differentiate '(x^2-1)/(x-1)' x
mathematishia school integrate 'x*sin(x)' x
mathematishia school integrate '2*x*cos(x^2)' x
mathematishia school inequality '(x-1)*(x+2)*(x-3)>=0' x
mathematishia school limit 'sin(3*x)/x' x 0
mathematishia school limit '(3*x^2+2)/(x^2-1)' x +infinity
mathematishia school periodic sin 2 0 1/2 x
mathematishia school trig_identity 1 1 0 -1
mathematishia school abs_sum 'abs(x-1)+abs(x+1)=4' x
mathematishia school piecewise x '-inf,0,0,0,-1,0;0,+inf,1,0,1,0' '-inf,+inf,0,0,0,2'
mathematishia school methods rootsfield '(x-1)^2' x C
```

The solve domain defaults to R; Q and C are explicit choices. The periodic operation means f(a*x+b*pi)=target, with nonzero rational a, rational b and exact rational or supported special-angle target. The trig identity coefficients multiply sin²(t), cos²(t), cos(2t) and 1 respectively; the expression must equal zero. Piecewise rows specify lower, upper, lower-closed, upper-closed, slope and constant; closure is 0/1 and the guards must cover the real line without overlap. The natural grammar is deliberately bounded; use explicit routes for roots, periodic equations, and affine absolute sums. Integral and limit methods are restricted to the certified forms in the capability index.

New strategies return a `checked_school_result` envelope with `status`, `method`, `request`, `answer`, and `evidence`. Fallback to a legacy native operation returns its normal problem-result JSON. `school methods` returns a separate `checked_method_results` envelope. Interpret partial, conditional, undefined, unsupported and resource failures as such; evidence is not necessarily a full teaching trace. Python accepts the same argument strings via `school(*args)`.

## Unified student solutions (opt-in v2)

```sh
mathematishia solution natural 'solve x^4-5x^2+4=0'
mathematishia solution natural 'solve sin(2x)=1/2'
mathematishia solution natural 'differentiate x^x'
mathematishia solution natural 'differentiate sqrt(x)'
mathematishia solution natural 'differentiate ln(abs(x))'
mathematishia solution integrate '(5*x+3)/(x-7)' x
mathematishia solution power_domain x 1/2
mathematishia solution power_derivative x 2/3 x
mathematishia solution inequality '(x-2)^2/(x+3)<=0' x
```

The JSON response contains the admitted request, restrictions, outcome,
evidence, teaching coverage/steps, warnings and alternative availability.
`complete_trace` denotes a checked strategy-level derivation, not a
guarantee of every intermediate classroom manipulation. Unsupported inputs
and partial results are not successful complete solutions. Use
`solution --alternatives ...` to request available legacy alternatives.
Natural-v3 is bounded notation, not unrestricted natural-language parsing.
The existing v1 commands remain available.

## Arithmetic and geometric sequences

```sh
mathematishia sequence arithmetic 3 2 10
mathematishia sequence geometric 8 -1/2 5
mathematishia sequence difference 3 10 21
mathematishia sequence ratio 8 -4
```

The prefix commands return versioned JSON with exact rational strings for
`last_term` and `sum`. Terms are one-based and limited to 128. A prefix of
length zero has a null last term and sum zero. The arithmetic parameter is
the common difference, and the geometric parameter is the common ratio.

Recover a difference from the first and nth terms or a ratio from the first
two terms. The status is `unique`, `any_rational`, or `no_solution`. Only a
unique result includes a rational value.
