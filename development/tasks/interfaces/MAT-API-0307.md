# MAT-API-0307 — WASM and service boundary feasibility

v1 | research_required | interfaces | priority 74 | expert | high risk | issue #185 | baseline 35a70963130ca49beca2fb3de0117ff974a65898. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-API-0301. Reverse edges derived from registry; owner manages execution. No dispatcher gate.

## Mathematical and engineering specification
Assess wasm32-unknown-unknown compilation of native kernel/serde/bigint; actual build evidence, unsupported OS/std, binary size, no production external solver. Pure byte-bounded request/response ABI, cancellation/resource policy, no arbitrary code execution; service feasibility only, no hosted app/deployment. Compare exact native fixtures and malformed bounds. Deliver decision and bounded prototype spec.

## Independently derived public keys
Exact1/3 and guards same native/WASM; invalid version refused; huge input capped; build failures recorded.

## Source and proposed ownership
Reuse existing exact types and checked context; verify exact source signatures and existing tests before implementation. Proposed paths are not evidence of absent functionality.
- development/architecture/MAT-API-0307.md (proposed path)
Deliver reviewed theorem, exact representations, conditions, proof/counterexamples, resource and termination policy and concrete follow-on implementation slices. No production implementation or mathematical completion claim.

## Public integration and acceptance
Specify future Rust/CLI/Python contract and limitations. Independent mathematical review required.

## Research
- ALG-041: [exact output and wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [robust parsing, typed wire and mathematical image input](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-059: [exact interval and directed-rounding arithmetic](../../research/33_CERTIFIED_NUMERICAL_ANALYSIS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
