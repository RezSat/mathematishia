# MAT-CAL-0802 — Elementary integration in one logarithmic extension with polynomial log powers

v1 | specification_drafted | calculus | #185 | high risk | large | priority 75 | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-CAL-0601, MAT-CAL-0306. Reverse edges derived from registry. Owner manages implementation. Additional scope IDs: X-006.

## Mathematical contract and implementation algorithm
Admit x>0 real, integrands x^m (ln x)^n, m integer −16..16, n integer0..16. For m=−1, primitive (ln x)^(n+1)/(n+1) by substitution. Else set I_n=x^(m+1)(ln x)^n/(m+1)−n/(m+1) I_(n−1), I0=x^(m+1)/(m+1). Degree n decreases, verify derivative recursively with log domain, retain original guard x>0 even if n0 originally syntactically ln x^0 under current definedness policy. General affine positive argument u=ax+b,a!=0, substitution dx=du/a, source u>0, same formula. Option log|x| on x!=0 independently per component derivative1/x, integer powers, verify substitution; no real log product rewrite or full Risch nonelementarity. n≤16, terms≤32, exact coefficients. Typed integration recurrence certificate includes m,n,u,lower recurrence and derivative identity.

## Derived acceptance keys, adversarial and boundary cases
∫ln x dx=x ln x−x; ∫x ln²x dx=x²(ln²x/2−ln x/2+1/4); ∫ln²x/x dx=ln³x/3. ∫ln(2x+1)dx=((2x+1)ln(2x+1)−(2x+1))/2. Reject x≤0, m=-1 division, lost affine factor.

## Source and exclusive proposed ownership
Existing elementary integration and checked derivative rules; compare supported polynomial-log cases before adding.
- crates/kernel/src/log_tower_integrals.rs (proposed path)
- crates/kernel/tests/log_tower_integrals_mat_cal_0802.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and interface
Private checked result/certificate construction, original guards and source binding, exact vs approximate and soundness vs completeness separately. Invalid/undefined/unsupported/partial/resource distinct. Cumulative work budget including verification; validate size/shape/bit/degree/term/output limits before allocation; proposed caps cannot bypass current policy. Native Rust only, no runtime CAS/LLM or new dependency without review. Add per-operation public Rust/CLI/Python parity through operation-wire-draft.md; register only after verified integration, not a generic fallback. Test derived keys, independent held-out fixtures, degenerate/negative/metamorphic/forged evidence, exact-head CI and independent mathematical review. Run actual cargo fmt/check/clippy/test --workspace per ENGINEERING.md and report unavailable checks. No readiness promotion on draft alone. The references anchor mathematical context; new derivations are coordinator proposals, not claims the imported research already proves every extension.

## Research
- ALG-015: [substitution and polynomial-times-elementary integration](../../research/08_CALCULUS.md)
- ALG-058: [elementary integrability and Risch-style dispatch](../../research/32_RATIONAL_AND_ELEMENTARY_INTEGRATION.md)
- ALG-044: [partial-function semantics and checked domain preservation](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
