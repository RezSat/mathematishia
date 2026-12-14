# Additive operation/1 candidate

The native registry and shared frontend implement a bounded candidate for the typed
operation contract (MAT-API-0301, MAT-API-0601). Existing expression, CLI, and Python
interfaces retain their existing behavior. The draft registry is not automatically
promoted to advertised capabilities.

Send one UTF-8 JSON object to `mathematishia operation --json` on standard input, or
pass the same JSON string to `mathematishia.operation_json` in Python. Both use the
same Rust frontend. Example:

```json
{"schema":"mathematishia.operation/1","operation":"polynomial.evaluate_exact","domain":"Q","arguments":{"polynomial":{"variable":"x","coefficients":[{"numerator":"1","denominator":"2"},{"numerator":"0","denominator":"1"},{"numerator":"1","denominator":"1"}]},"at":{"numerator":"1","denominator":"2"}}}
```

The initial routes are polynomial.evaluate_exact, integer.rational_reconstruct,
polynomial.ntt_convolve, matrix.modular_solve, number_theory.pell and
number_theory.prime_sieve. The returned envelope distinguishes exact, empty,
partial, invalid, unsupported, undefined, resource and verification_failure.
The certificate fields are summaries of native checked computation, not importable
proof objects. Modular solve reports unresolved when reconstruction cannot certify
a solution; it does not assert inconsistency. Convolution reports reference
fallback separately. Normalized coefficient data is not a certificate of a prior
source expression's domain or definedness.

Integers and rational numerator/denominator fields are canonical decimal strings,
with reduced rationals and positive denominators; metadata counts are nonnegative
JSON integer tokens. Arrays of polynomial coefficients are in ascending degree.
The parser rejects duplicate keys, unknown fields, noncanonical rationals and
malformed UTF-8, and caps input bytes, nesting, node count and output bytes.
Optional named limits may only decrease the evaluation context's limits. Scalar
decoding is separately bounded before kernel dispatch; the kernel uses its
existing metered checks. The CLI returns a structured JSON error envelope for
mathematical and admission failures (exit zero); transport I/O failures exit two.

The shared request and expected-response JSONL files are exercised through the
native adapter, actual CLI process and Python extension. All new operations remain
bounded candidates pending the applicable review/acceptance criteria. There is no
claim of arbitrary-domain support, independent review, full draft coverage or
backward compatibility beyond the existing interface regression suite.

## Exact matrix and polynomial extension

Adds matrix.solve_certified (A,b), matrix.rational_canonical (matrix), polynomial.pseudo_divrem (left,right), polynomial.gcd_modular (left,right) and polynomial.multipoint (nodes, mode plus polynomial or values). Dense matrices use positive shape and row arrays; integer polynomials use variable and ascending decimal-string coefficients. Both polynomial operands must have the same variable. Interpolation returns a polynomial in x; rational canonical factors use t. Primitive GCD is not included in the pseudo-division route. All certificate objects are checked computation summaries, not an import format. The same JSONL fixtures exercise native/CLI/Python. Native mathematical bounds and incomplete-domain caveats remain in force.
