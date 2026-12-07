# MAT-CAL-0312 — Area between polynomial curves and volume of revolution

v1 | specification_drafted | calculus | priority 78 | large | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-ALG-0201, MAT-ALG-0203, MAT-ALG-0212. Reverse edges derived from registry. Owner assigns execution. No worker infrastructure gate.

## Objective and mathematical specification
Real polynomial f,g on rational [a,b]; isolate difference roots, split and choose exact signs. Area Σ sign*(primitive(f−g)(right)−left) using algebraic values; verify partition and nonnegative result. Disk volume about x-axis for region between nonnegative f>=g: π∫(f²−g²), verify order/nonnegative via sign solver; otherwise refuse (axis crossing needs radial set logic). Arc length polynomial curve y=f(x): exact for derivative constant sqrt(1+c²)*(b−a); otherwise return definite integral sqrt(1+f'^2) with certified quadrature design, no guessed elementary primitive. Cap degree<=8 and splits<=16.

## Independently derived public acceptance keys
Between x and x² on [0,1] area1/6; f=x,g=0 [0,1] disk volume π/3; line y=3x/4 length5/4 on [0,1]. Reject using signed area when curves cross, negative radius assumption.

## Source and ownership
integration.rs, root isolation, prior algebraic tasks.
- crates/kernel/src/integral_applications.rs (proposed new path)
- crates/kernel/tests/integral_applications_mat_cal_0312.rs (proposed new path)
- crates/kernel/src/lib.rs (existing path at pinned tree)
Use private checked result/certificate constructors and explicit typed status. Preserve legacy API; no production CAS/LLM or new dependency without review. Charge one cumulative work budget across child algorithms and verification; check expression/degree/scalar/intermediate limits before allocation. Return invalid, undefined, unsupported, partial and resource outcomes distinctly. Tests must mutate certificate inputs, omitted components, domain and bound fields; no comparison by floating tolerance for exact claims.

## Public and acceptance gates
Native Rust kernel first. Public route deferred to the subsystem parity task (same typed request/result, Rust/CLI/Python, exact representations, no Python solver); preserve existing wire schemas. Add Rust positive/negative/boundary/degenerate/metamorphic fixtures and separately controlled unseen keys. Public keys here are coordinator-derived, not executed tests or independent review. Verify claimed completeness separately from soundness; exact-head CI, cargo fmt/check/clippy/test --workspace (per ENGINEERING.md), actual review and post-merge evidence; report unavailable checks.

## Research references
- ALG-013: [symbolic differentiation with domain tracking](../../research/08_CALCULUS.md)
- ALG-019: [constrained extrema and coordinate transformations](../../research/09_MULTIVARIATE_MATHEMATICS.md)
- ALG-039: [interpolation, integration and optimization](../../research/17_NUMERICAL_METHODS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
