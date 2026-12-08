# MAT-API-0604 — Parametric systems, semialgebraic and transcendental solver routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-API-0502, MAT-SOL-0303, MAT-SOL-0501, MAT-SOL-0304, MAT-SOL-0305, MAT-SOL-0601, MAT-SOL-0602, MAT-SOL-0402. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Do not merge conditional and unconditional solutions. Use structured case guards and source domain; real set output may include exact Root endpoints, not approximations. CAD input Boolean tree over explicit polynomial atom IDs; quantifier and variable order required. Transcendental bracket never presented as complete global solution.

## Individual operation contracts
### equation.parameter_quadratic
- Kernel prerequisites: MAT-SOL-0303.
- Admitted domain: R.
- Arguments: parameter:S,variable:S,a:Poly,b:Poly,c:Poly.
- Payload: cases:[{parameter_set:Set,solution:Set-or-symbolic-family}],coverage.
- Exact or independently derived acceptance key: t x²−1=0 t>0 ±1/sqrt t, t<=0 empty.
- Negative/adversarial cases: a=0 case omitted.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### equation.parameter_linear_system
- Kernel prerequisites: MAT-SOL-0501.
- Admitted domain: R.
- Arguments: parameter:S,variables:[S],A:[[Poly]],b:[Poly].
- Payload: rank_strata,guarded affine/empty/unique solutions.
- Exact or independently derived acceptance key: t x=1, t0 empty, else1/t.
- Negative/adversarial cases: singular stratum dropped.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### equation.exp_log_affine
- Kernel prerequisites: MAT-SOL-0304.
- Admitted domain: R.
- Arguments: kind:exp|ln, a:Q,b:Q,c:Q,variable:S.
- Payload: solution:Set-or-ExprResult.
- Exact or independently derived acceptance key: ln(2x−1)=0 ->1.
- Negative/adversarial cases: constant undefined log, nonpositive exp rhs.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### equation.triangular_system
- Kernel prerequisites: MAT-SOL-0305.
- Admitted domain: R.
- Arguments: variables:[S],generators:[MVPoly].
- Payload: finite tuples of selected roots,complete/unresolved.
- Exact or independently derived acceptance key: x−y=0,y²−2=0 matching ±sqrt2 pairs.
- Negative/adversarial cases: opposite-sign pairing.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### logic.cad_exists_forall
- Kernel prerequisites: MAT-SOL-0601, MAT-SOL-0602.
- Admitted domain: R.
- Arguments: variables:[S,S],atoms:[MVPoly+relation],formula:Boolean AST,quantifier:exists|forall.
- Payload: parameter_set:Set, cylindrical_cells,coverage.
- Exact or independently derived acceptance key: exists y: y>x and y<0 ->x<0.
- Negative/adversarial cases: nullified atom omitted, unsupported shared factor.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### equation.monotone_root_bracket
- Kernel prerequisites: MAT-SOL-0402.
- Admitted domain: R.
- Arguments: source:E,variable:S,interval:Interval,width:Q.
- Payload: root_enclosure:Interval,existence,uniqueness,scope.
- Exact or independently derived acceptance key: e^x−2 on[0,1] unique root ln2 enclosure.
- Negative/adversarial cases: derivative sign unproved, false global complete.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0604.rs (proposed path)
- crates/python/tests/mat_api_0604.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2012, MAT-API-2013, MAT-API-2014, MAT-API-2015, MAT-API-2016, MAT-API-2017. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
