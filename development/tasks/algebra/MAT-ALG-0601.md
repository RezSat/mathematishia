# MAT-ALG-0601 — Exact oriented complex winding certificate on rational rectangles

v1 | specification_drafted | algebra | issue #185 | high risk | priority 78 | large | source baseline 35a70963130ca49beca2fb3de0117ff974a65898.
Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0302, MAT-ADV-0301, MAT-ALG-0203. Reverse edges derived from registry. Owner controls implementation. This is a concrete draft, not reviewed or assigned.

## Implementation contract and reasoning

Input nonzero P in Q(i)[z], degree 0..8, rectangle l<r,b<t rational, CCW orientation. Output integer count of zeros WITH multiplicity in interior or BoundaryRoot/Resource. No roots on boundary allowed; no approximate samples.
1. Parameterize vertices v0=l+ib, v1=r+ib, v2=r+it, v3=l+it, v4=v0. For each edge z=v_j+s(v_(j+1)-v_j), expand P(z) by exact Gaussian rational Horner to U_j(s)+i V_j(s), 0<=s<=1. Compute gcd(U,V) in Q[s], with gcd(0,V)=monic(V); both zero means whole edge zero and reject. Check endpoints exactly and all real gcd roots in (0,1) via complete real isolation. Any common zero is a boundary root.
2. Select a ray avoiding every vertex image: try directions d=1+i k for k=0..4. Each nonzero vertex excludes at most one k because Im(P(v)*conj(d))=0 linear in k (if real part zero, nonzero imaginary excludes none). Choose first k for which all vertex imaginary parts after rotation are nonzero. Rotate each edge by conj(d); set R=U+k V, I=V-k U. Nonzero endpoints ensure I is not identically zero.
3. Isolate DISTINCT real roots s in (0,1) of I. For each, obtain signs of R(s) and I on the left/right using exact algebraic sign and rational samples in consecutive root-free intervals (endpoints 0,1). R cannot be zero by step 1. If R(s)>0 and I changes negative to positive, contribute +1; positive to negative −1; tangency contributes 0. If R<0 contribute 0. Sum over four edges, no corner contributions because ray avoids vertices.
4. Proof: along the nonvanishing closed curve P(boundary), choose argument branch with cut on positive real ray and range (0,2π). An upward crossing jumps branch value from near 2π to near 0, so continuous argument gains 2π; downward loses 2π. On intervals without crossings branch argument continuous and total endpoint changes telescope. Winding equals signed crossing sum; argument principle for a polynomial with no boundary zero gives interior multiplicity count. Independent reviewer must confirm this sign convention and theorem.
Proposed CountCertificate {normalized_input, rectangle, ray_k, edge_polynomials, boundary_gcd_proofs, complete_imag_root_sets, signs, sum}; verifier recomputes edges and all crossings, checks sum in [0,deg]. Constant P !=0 count0. No root count based only on endpoints or floating phase unwrapping. Cap 4 edges, 8 roots per edge, 5 rays, total bit/work caps; if signs unresolved return Resource, not zero.

## Acceptance fixtures and failure tests

P=z rectangle [-1,1]² count1; P=z² count2; P=z²+1 rectangle [-2,2]² count2; P=z²+1 rectangle [-1,1]×[1/2,3/2] count1; rectangle with bottom y=0 and P=z must report BoundaryRoot. P=1 count0; P=z-2 on [-1,1]² count0. Test tangent I with even multiplicity, vertex lying on initial ray, all four crossings signed. Mutate ray, swap orientation, omit one crossing, forge R sign or gcd count; verifier rejects. Conjugating polynomial and reflecting rectangle preserves count.

## Source and ownership

real_root_isolation.rs exports isolate_real_roots/verify_real_root_isolation; use new multiplicity-aware wrapper MAT-ALG-0201, algebraic sign MAT-ALG-0203. Existing ALG-0302 remains review gate; isolation MAT-ALG-0401 consumes this concrete count.
- crates/kernel/src/complex_winding.rs (proposed path)
- crates/kernel/tests/complex_winding_mat_alg_0601.rs (proposed path)
- crates/kernel/src/lib.rs (existing at pinned tree)

## Completion and public exposure

Use a checked private certificate constructor and explicit result/status; distinguish invalid input, undefined, unsupported, partial and resource exhaustion. One cumulative work budget includes verifier; preflight bit, term, degree, shape and output limits. Caps below are initial admission proposals, not authorization to widen current limits. Keep original source, guards and exact versus approximate semantics. No external CAS in production, no new dependency without owner review. Verify soundness and completeness separately. For each supported operation add native Rust API plus shared CLI JSON and Python wrapper via operation-specific parity; never compute mathematics in Python. Add exact fixture keys, adversarial certificate mutations, degenerate inputs, metamorphic cases, and independently held-out examples. Actual cargo fmt/check/clippy/test --workspace, exact-head CI, independent mathematical review and post-merge evidence are required. The fixtures here are derived design keys, not executed tests.

## Research anchors

- ALG-007: [Sturm root isolation and multiplicities](../../research/06_EQUATION_SOLVING.md)
- ALG-048: [canonical real algebraic numbers and order](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- ALG-050: [complex algebraic root isolation by argument principle](../../research/30_ALGEBRAIC_NUMBERS_AND_CERTIFIED_ROOTS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
