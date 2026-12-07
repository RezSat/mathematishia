# MAT-NUM-0201 — Certified rational enclosure of pi via Machin identity

Specification v1; review-gated draft; baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50. Priority 82; medium; high risk; Rust/local-shell. Issue #185. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NUM-0001, MAT-NUM-0101. Reverse edges derived. No dispatcher gate.

## Scope, algorithm and proof obligations
Existing analytic_constants.rs exact one-step identities only, trigonometry PiMultiple exact special angles; no duplicate symbolic pi. New certified numerical constant enclosure using π=16 arctan(1/5)−4 arctan(1/239). Derive: let a=arctan(1/5), tan2a=5/12, tan4a=120/119. b=arctan(1/239); tan(4a−b)=(120/119−1/239)/(1+(120/119)(1/239))=1; 0<4a−b<π/2 (a<1/5 =>4a<0.8<π/2 using elementary π>2, b<a and 4a−b>0), hence angle π/4. Need reviewer validate branch proof, no circular numeric pi dependency. For rational z in (0,1), arctan z=Σ_{k=0}^{N−1}(-1)^k z^(2k+1)/(2k+1)+remainder bounded in magnitude by next term with sign (-1)^N (alternating decreasing terms, Taylor from geometric series integration). Construct interval between S_N and S_N+next term. Compute each term by recurrence exact rational multiply z² and ratio (2k+1)/(2k+3), sign alternating. For A=[a_l,a_u],B=[b_l,b_u], pi interval [16a_l−4b_u,16a_u−4b_l]. Target width positive rational, choose N deterministically increment both or choose wider weighted tail; N<=128 each; check exact width <= target; on cap return ResourceRefusal or explicit certified enclosure not claimed target (default refuse). Verify exact sum/next term, N, branches, directed subtraction and width; no f64. Bit growth denominator and cumulative rational work bounded, existing context caps stricter; no backend selection.

Keys: with N=1 both, a∈[1/5−1/375,1/5]=[74/375,1/5]; b∈[1/239−1/(3*239³),1/239]; pi lower=16*74/375−4/239, upper=16/5−4*(1/239−1/(3*239³)); exact positive width. With N>=4 for both, expect enclosure within (3.14159,3.14160) by exact rational comparison (reviewer independently verify, not decimal oracle); pi>3 and pi<22/7 checked for sufficiently narrow enclosure. Reject missing negative coefficient reversal, forged narrower bound, z outside alternating domain, incorrect identity branch, width<=0, cap exceeded. Monotone enclosure nesting as terms increase; no claim correctly rounded digits unless separate rounding certificate.

## Proposed owned paths
- crates/kernel/src/certified_constants.rs
- crates/kernel/tests/pi_enclosure.rs
- crates/kernel/src/lib.rs
New paths are planned, not existing. Reuse existing exact types; no new dependency or CAS solver. Enforce stricter existing resource bounds and one cumulative work budget; fail closed on malformed data, uncertified conditions and exhausted verification. Preserve existing interfaces; separate new public route work unless explicitly included.

## Acceptance and evidence
Coordinator-derived public keys above are not independent review or engine test execution. Add distinct unseen cases, mutate every evidence field, prove source binding and completeness where claimed; test budget boundaries, reproducibility and existing regressions. Run cargo fmt --all -- --check; cargo check --workspace --all-targets --all-features --locked; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --all-features --locked. Record actual exact-head seven CI jobs, command results/unavailable commands, independent review, scope, limits and post-merge evidence. Owner assigns and integrates.

## Research
- ALG-037: [interval and ball arithmetic](../../research/17_NUMERICAL_METHODS.md)
- ALG-060: [certified elementary functions and constants](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
