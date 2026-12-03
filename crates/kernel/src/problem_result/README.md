# Shared problem request and result, schema v1

The kernel owns dispatch and serialization. Frontends parse their input using the
shared parser and construct a typed `ProblemRequest`. They must preserve the
original `DomainExpression` (including conditions), rather than reconstructing it
from a simplified display string. `dispatch_problem` selects the existing checked
algorithm, then publishes its independently verified result. Neither frontend
should reimplement that algorithm.

## Operations

| Operation ID | Statement | Supported domain and scope |
| --- | --- | --- |
| `equation.linear` | Equation | Q, univariate linear |
| `equation.rational_linear` | RationalEquation | Q, restricted rational equation |
| `polynomial.rational_roots_degree_two` | PolynomialZero | Q, degree at most two |
| `polynomial.complex_roots_partial` | PolynomialZero | C, checked roots and unresolved cofactor |
| `equation.auto` | SourceEquation | Q: rational quadratic; C: unrestricted polynomial, otherwise rational-only partial result |
| `polynomial.expand` | Expression | Q/R/C, bounded polynomial in explicit ordered variables |
| `calculus.differentiate` | Expression | Existing verified differentiation scope |
| `calculus.integrate` | Expression | Q/R/C, existing polynomial and supported elementary antiderivatives |
| `calculus.rational_limit` | Limit | R, rational expression at a finite rational point; left, right or two-sided |
| `inequality.rational` | Comparison | R, existing rational sign decomposition and exact algebraic bounds |
| `rational.evaluate` | RationalEvaluation | Q, rational point |
| `analytic.evaluate_exact` | Expression | R, no variables, bounded checked analytic identities and exact literals |

See `ProblemOperation::stable_id` for the authoritative IDs. The original
request and the result domain are separate fields. An empty rational root set
never establishes the absence of complex roots. The two partial forms distinguish
an unresolved polynomial cofactor from a restricted answer scope or unfinished
exact rewrite. Antiderivatives are primitives, not a claim about arbitrary
integration or definite integrals. No general transcendental root solving,
symbolic parameter solving, or numerical approximation is introduced.

## Wire format

`ProblemRequest::to_json` emits a versioned object containing the request.
`ProblemResult::to_json` emits an object with keys in this order:
`schema_version` (1), `request`, `result_domain`, `outcome`, `restrictions`,
`evidence`. The nested request contains `operation`, `statement`, `variables`,
`domain`. Domain IDs are Z, Q, R, C. Statements and expression nodes use
structural `kind` tags. Integers are decimal strings; rationals have decimal
string numerator and denominator, not floating point numbers. Polynomial
coefficients are arrays in ascending degree order. Algebraic roots retain their
minimal polynomial and branch; intervals retain their endpoints and closure
flags. The wire encoder is the authoritative field/tag definition.

Outcome statuses: `complete`, `conditional`, `partial`, `no_solutions`,
`all_admissible`, `unsupported`, `undefined`, `resource_refusal`. Complete
and conditional outcomes have an answer; partial outcomes have an answer and
either an unresolved polynomial or a reason. Unsupported, undefined and resource
refusal have a reason and no proof marker. Evidence is null or an object with
`checked_by` and actual verified step references. A proof marker is not a
serialized certificate and cannot be used to construct a trusted result.

Restrictions include original expression conditions and excluded polynomial zero
sets, even where cancellation removes a denominator or a limit exists at a hole.
Use source-preserving statements for parsed inputs; the lower-level Equation and
PolynomialZero statements cannot recover restrictions lost by the caller.

Serialization is output-only, deterministic for the same typed value, and
bounded (2 MiB output, expression depth 128, scalar bit length 16384).
Serialization failure is separate from mathematical resource refusal. No decoder
or floating-point conversion is supplied. The existing configurable algorithm
budgets remain in force; exact analytic rewrites are capped at 16. Frontends
should present unsupported and partial outcomes explicitly, never as success
without qualification.

The `polynomial.equation` operation accepts `PolynomialZero` over Q, R or C. Its answer uses the existing exact root representation (including multiplicities); `result_domain` specifies which roots are admitted. The `source_bound_polynomial` evidence marker denotes independently checked solution-set and factor-search evidence. Bound domain expressions include `construction_domain`; an absent field denotes legacy unbound provenance.

## Additive native contracts

Existing operation IDs and version-1 request/result fields are unchanged.
Consumers should discriminate by operation and structural kind, and reject
unknown kinds rather than interpreting them as a complete answer. New native
operations do not parse source text or establish missing construction history.

| Operation ID | Statement kind | Scope |
| --- | --- | --- |
| `equation.absolute_affine` | `absolute_affine` | R, total native affine absolute chains, one matching variable |
| `trig.special_angle` | `special_angle` | R, no variables; explicit rational multiple of pi |
| `trig.zeros_partial` | `trig_zeros` | R, one angle variable; sine and cosine only |
| `polynomial.groebner_basis` | `ideal` with null target | Q-polynomial ring, native bounded lexicographic basis |
| `polynomial.ideal_membership` | `ideal` with target | Q-polynomial ideal membership, not radical membership or geometric solving |

Absolute expressions carry the base affine map and ordered inner-to-outer
layers. Solution intervals are closed at finite endpoints; null lower/upper
bounds mean negative/positive infinity respectively. Sign cases include their
exact interval, signs and optional solution. No solutions retain the verified
empty union under `evidence.detail`. Parsed restricted expressions must not be
lowered to this total-function input by discarding source conditions.

Special-angle certificates retain the original rational pi multiple, function,
domain, reduced tick and exact rational or algebraic root (including branch).
Tangent poles are checked undefined results with `reason: tangent_pole` and
certificate under `evidence.detail`. Partial trig zeros contain two verified
special-angle certificates, never a general integer-parameter solution set.
The reason is `periodic_completeness_unavailable`. Other angles, domains and
tangent equations are unsupported; the native scalar limit is retained.

Ideal inputs are original domain expressions; historical restrictions are
retained and refused, never silently discarded. Sparse polynomials carry
canonical variable order and exact coefficient/power pairs. Basis certificates
include both ideal inclusions (representations and generator reductions) and
all final S-pair reductions. Membership contains the checked basis certificate,
exact reduction and a boolean member status. A false member status establishes
nonmembership only in that Q-polynomial ideal. Native resource limits and the
context's tighter limits apply. Malformed evidence cannot acquire a proof marker.

The version-1 evidence object retains its existing `checked_by` and `steps`
fields. Only native empty absolute solutions and checked tangent poles add
`detail`. Ordinary unsupported, undefined and resource-refusal outcomes still
have null evidence. Complete native results carry certificates as answer data;
a proof marker alone remains insufficient to reconstruct a trusted result.

### Checked structural records

`StepRecords::to_checked_json(evidence, limits)` independently rechecks the
records against the supplied original native evidence before projecting a
separate version-1 envelope: `kind: checked_step_records`, `domain`,
`source_conditions`, `steps`, `conclusion`. Claims preserve their relation
and structural operands, not prose. Premise order, stable rule IDs, source
condition indices, exact proved nonzero coefficients and evidence indices are
retained. Existing distribution, linear, derivative and both polynomial
division record kinds are supported. This is not a decoder or a standalone
proof; record verification and serialization errors remain distinct. New
worker-specific record variants require explicit adapter agreement.


`equation.source_bound` accepts original source equations over Q, R or C. It independently checks denominator exclusions, reduced residual identity and admitted root sets; higher-degree unresolved cofactors stay partial. The public `solvefield` command selects this operation, without changing the legacy `equation.auto` contract.

`OrderedDivisionTrace::to_checked_json` rechecks actual ordered polynomial division transitions against the original dividend and ordered divisors. Its separate envelope has kind `checked_ordered_division`, domain Q, original operands, steps, quotients and remainder. Each step contains its index, previous premise (null at the first step), stable rule ID, optional divisor index, pending polynomials before and after, and exact monomial factor. A reduction means before = after + factor * divisor, whereas moving a term to the remainder means before = after + factor. These are not simple expression equalities. The trace cannot be inferred from a final-only certificate.

### Optional verified methods

The existing request and result JSON remain byte-for-byte unchanged. Use
`ProblemResult::dispatch_with_methods(context, request, false)` for the normal
fast path with method metadata, or pass `true` to attempt one alternative.
The separate version-1 `checked_method_results` envelope contains a nullable
`primary_method`, the unchanged primary result, and an alternative status
(`not_requested`, `not_applicable`, `primary_not_complete`, `failed`, or
`verified`). The original result remains authoritative if exploration fails.
Native errors remain typed in Rust; a failed wire result reports the reason
category and, when available, the resource kind. No failure establishes an
empty solution set.

The first verified pair is deliberately narrow: an unrestricted degree-two
polynomial over C with a repeated rational root. The direct source-bound
quadratic certificate is compared with native square-free decomposition and
linear-factor root evidence. The latter obtains a multiplicity-two linear
factor through the GCD-based square-free algorithm. Ordinary split quadratics
are not advertised as distinct methods because the factorizer uses a
discriminant internally for square-free quadratics. Exact root multiplicity,
domain and restrictions must agree after independent native verification.
The alternate retains its actual checked factorization (scalar unit, factor
and multiplicity); no step trace is synthesized. Its nested result uses
`polynomial.complex_roots_partial` with a complete outcome; the original
request remains the primary `polynomial.equation` request.

For example, coefficients [18, -12, 2] produce the exact repeated root 3,
with factor x - 3, scalar unit 2 and multiplicity 2. Externally generated
evidence can be supplied via `ProblemResult::adapt_with_alternative`; the
direct certificate must contain a degree-two proof, and the second method
must supply a separately verified native linear factorization certificate.
Other methods, restricted sources, partial answers and repeated method
claims are not promoted into alternatives. The normal context limits apply
per native call; at most one extra search is attempted, not an unbounded
planner. The aggregate JSON is subject to the existing 2 MiB output limit and
each nested result keeps the scalar/depth limits. The envelope is output-only.

Method names are additive; unknown or absent method IDs must not be interpreted
as proof. The existing checked linear and symbolic derivative methods also
have stable metadata in the optional envelope. Coordinator delivery can
re-export `MethodEnvelope`, `MethodId`, `AlternativeStatus`,
`AlternativeError` and `VerifiedAlternative` from the kernel root as needed;
the existing public `ProblemResult` associated entrypoints do not require
changes to shared module registration.

## Checked school result envelope (v1)

The opt-in native school projection uses the same bounded canonical encoder and verifies native certificates before serialization. It has `schema_version: 1`, `kind: "checked_school_result"`, `status`, `method`, `request`, `answer`, and `evidence`. Exact rationals and algebraic roots use the existing wire shapes. Source-bound expressions retain conditions; infinity and periodic arguments are explicit typed inputs. Evidence is specific to the method and may be absent (for example an exact principal square root). A method name alone is not a proof or full teaching trace. Unsupported/refused operations may return typed errors; a fallback native operation uses the unchanged problem-result envelope. `school methods` uses the independent methods envelope above. This is an output-only projection, never an admission authority for untrusted JSON.

## Unified checked solution (v2, opt-in)

`ProblemResult::dispatch_solution_json(context, request, include_alternative)`
uses legacy dispatch and `ProblemResult::school_solution_json` selects the
source-checked school routes first. Existing v1 methods are unchanged. A
`MethodEnvelope` can also be projected with `to_solution_json`; it is
immutable and already checked. The five standalone school operations have
corresponding `school_*_solution_json` associated functions. These functions
return typed errors for verification failures and standalone refusals; standard
school request scope/domain/resource refusals use explicit outcome statuses.

The stable v2 kind is `checked_solution`. Fields: operation, nullable method,
typed request (including source domain, construction conditions and external
history flags in operand order for standard requests), result_domain,
restrictions, outcome (status and optional answer/reason/unresolved data),
method-specific checked evidence, teaching (coverage and steps), warnings,
and alternative. Source is the admitted typed statement, not recovered raw
text. Standalone school requests retain their existing typed inputs; their
source conditions and periodic pole families are explicitly projected where
applicable. Structured
rational/algebraic/expression values use existing exact wire types. No parsing
of rendered strings is necessary. Unknown method is null, not a guessed
algorithm. Evidence may contain native references rather than full proofs.

Teaching coverage distinguishes `none`, `checked_final_answer`,
`local_evidence`, `partial_trace` and `complete_trace`. The native
polynomial, rational-calculus and inequality strategies independently
verify their source-bound teaching records before encoding. Complete means
complete at the supported strategy granularity, not every elementary
algebraic manipulation. Partial factor searches and resource-limited
record generation cannot be promoted to complete. Other evidence has an
empty steps array and a teaching warning where appropriate. Legacy
symbolic derivative records are checked against their original source
and operand dependencies.

The real-power derivative endpoint independently checks both domain and
calculus contracts and requires agreement on the selected real branch and
source/derivative obligations. Its restrictions object separates these two
sets; it does not claim a maximal derivative domain. Supported logarithmic
primitives carry a checked polynomial identity and a per-connected-component
constant scope. They are local evidence, not complete teaching traces.
The natural-v3 frontend admits typed operands without reconstructing
their provenance from rendered expressions.

Optional legacy alternatives use the existing independent verification and
same-result checks. Alternative failure cannot modify the primary. School
alternative exploration is not implemented in this increment; requesting it
on a school-specific route returns `not_available`, not a fake alternative
or a claim of inapplicability. The standard fallback retains the existing
legacy optional search. The same 2 MiB aggregate encoder, depth and scalar
limits apply to all output; the native call count is bounded by the fixed
school selection and at most one legacy alternative attempt. Native budgets
are per call, not a cumulative time guarantee. A failed encoding returns an
error, never a truncated success. This is output-only, not a trusted decoder.
