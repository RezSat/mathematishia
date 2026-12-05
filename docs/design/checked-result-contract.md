# Checked result compatibility contract

The Rust kernel owns mathematical admission, verification and resource limits.
The native API returns checked outcomes and typed evidence. CLI and Python
project those outcomes through the shared encoders.

## Exact values and sets

- Encode integers as decimal strings. Encode a rational as a reduced numerator
  and positive denominator, both decimal strings. Preserve exactness in adapters.
- Reuse the kernel's exact quadratic root representation: minimal polynomial
  plus a branch selector, or an exact rational. Use the exact comparison
  appropriate to that representation.
- A real interval carries two ordered bounds and two closure flags. Infinite
  bounds are open. Equal closed bounds denote a singleton. A finite root set
  includes multiplicities where the checked operation supplies them. A
  no-solution or all-admissible result is relative to the declared domain and
  retained restrictions. A partial root list includes its unresolved scope.

## Versioned projections

The established v1 JSON surfaces retain their field meanings and stable
identifiers. The opt-in unified solution is a v2 `checked_solution`. Its
`request`, `result_domain` and `restrictions` bind evidence and outcomes to
the admitted source. `teaching.coverage` distinguishes a checked result,
partial or local evidence, and a complete verified trace. An alternative
has checked method evidence or an explicit unavailability state.

Extensions add operation-specific fields or variants through the shared
encoder. A change to an existing field's meaning or shape requires explicit
versioning. Domain refusal, mathematical nonexistence, undefined inputs,
partial solutions and resource refusal remain separate. A kernel resource
refusal carries a stable reason in its outcome. An encoding limit is a
`ProblemWireError`; callers must never receive truncated result JSON. Existing
encoder caps are 2 MiB of output, depth 128 and 16,384 bits per scalar.

## Approximation and graph requirements

Reserve explicit result variants for certified approximations. Each result
must carry an exact enclosure or a stated error bound, its domain and
evidence that the bound applies. Any graph samples carry their evaluation
precision or approximation status and separate segments at known poles,
holes or domain breaks. A sample is distinct from a certified intercept or
extremum. The numerical and graph work packages will settle the concrete
enclosure and segment types after their verification contracts are available.

The test suite fixes exact scalar, schema and resource semantics for the
legacy and unified public projections.
