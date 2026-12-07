# MAT-ALG-0211 — Exact nonmonic rational factorization via bounded monic integral transformation

Specification v1, review-gated draft. Baseline 3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50; priority 80; large; high risk; Rust and local-shell; issue #185. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0210. Reverse edges derived from registry. Owner assigns execution; no dispatcher gate.

## Mathematical specification and implementation
Scope nonzero Q[x], degree<=8; nonmonic transformation after existing square-free decomposition into monic Q[x] factors with multiplicities. For each monic rational square-free q, clear denominators L=lcm positive; integer F=Lq, divide content c=gcd absolute coeffs, normalize positive leading a; primitive F=a q. Set P(y)=a^(n−1)F(y/a) monic integral, coefficients P_i=F_i*a^(n−1−i) for i<n, P_n=1. n=1 direct rational linear; constants return unit; zero invalid. Transformation is invertible over Q via y=ax and nonzero scalar, preserves irreducibility and multiplicities. Coefficient blowup checked before multiplications; if transformed coefficients outside MAT-ALG-0210 caps, return original q unresolved, never a guessed factor. Factor P using prior task. For each monic integral factor H(y) degree d, map h(x)=H(ax)/a^d monic Q[x]; exact product of mapped factors q because P(ax)=a^(n−1)F(x)=a^n q(x). Irreducibility inherited via invertible linear substitution; no extra modular search required for backmap. Preserve square-free multiplicity exponent and original rational unit u=lc(original); output monic factors and unresolved components; verify decomposition, denominator/content identities, exact P coefficients, factor proof tree, each backmap, product u*product h_i^m and completeness iff all mapped leaves irreducible. Never call primitive integer factor itself monic unless normalized. Limit degree8, transformed coefficients<=10000 per existing reconstruction scope, scalar/work caps cumulative; if q denominator lcm huge, refuse early. No general nonmonic Hensel algorithm in this task.

Keys: F=6x²+5x+1, a=6, P=y²+5y+6=(y+2)(y+3); monic factors x+1/3, x+1/2, unit6. (3/2)(x−1/2)^2(x²+1) => unit3/2, repeated x−1/2 multiplicity2, x²+1 multiplicity1. q=x²+1/2: F=2x²+1, P=y²+2, irreducible, maps to original q. q=x²−1/4: F=4x²−1, P=y²−4, map x±1/2. Negative input scaling unit negative. Reject altered exponent n−1−i, zero a, wrong multiplicity, backmap dividing by a^n instead of a^d, forged irreducibility, denominator blowup and partial promoted complete. Derive exact expected products manually; existing low-degree paths preserved.

## Proposed exclusive paths
- crates/kernel/src/rational_factorization.rs
- crates/kernel/tests/nonmonic_transform_factorization.rs
Paths absent at baseline are planned. Do not alter public contracts without reviewed migration. Reuse checked exact types and existing kernel operations; no external CAS, no new dependencies. Check bit/work/degree/term caps before allocation, cumulative budgets across all child calls and verification; stricter existing caps win. Refusal is not proof of nonexistence. No approximate equality or unverified proof promotion.

## Acceptance
Public keys above are coordinator-derived, not an executed Mathematishia test suite or independent review. Independent reviewer adds unseen fixtures and invalid witness mutations, validates mathematical proof and source binding; test limit at boundary and one below, determinism, legacy regressions and malformed data. Require actual cargo fmt --all -- --check, cargo check --workspace --all-targets --all-features --locked, cargo clippy --workspace --all-targets --all-features --locked -- -D warnings, cargo test --workspace --all-features --locked, seven exact-head CI jobs, independent review and post-merge evidence. Report unrun checks; no task completed on specification alone.

## Research references
- ALG-005: [polynomial Euclidean algorithm and rational functions](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-006: [square-free and modular factorization](../../research/05_SYMBOLIC_ALGEBRA.md)
- ALG-052: [complete modular rational factoring (Zassenhaus-style) and lattice alternative](../../research/31_FACTORING_GROEBNER_AND_ELIMINATION.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
