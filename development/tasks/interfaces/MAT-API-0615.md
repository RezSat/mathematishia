# MAT-API-0615 — Probability distribution and statistical inference routes

v1 | specification_drafted | interfaces | issue #185 | high risk | large | priority 76 | pinned main 35a70963130ca49beca2fb3de0117ff974a65898.
Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-STA-0301, MAT-STA-0701, MAT-STA-0102, MAT-STA-0302, MAT-STA-0401, MAT-STA-0502, MAT-STA-0303, MAT-STA-0501, MAT-STA-0601, MAT-STA-0504, MAT-STA-0305, MAT-STA-0402, MAT-STA-0703, MAT-STA-0704, MAT-STA-0403, MAT-STA-0503, MAT-STA-0602. Reverse edges derived from registry. Owner manages implementation.

## Shared contract
Read [operation-wire-draft.md](../../contracts/operation-wire-draft.md). This is proposed additive API, not existing registered operations. Existing ProblemOperation::stable_id, problem JSON v1, solution v2 and legacy CLI/Python routes unchanged.

## Implementation instructions
Distinguish exact probability, certified tail, quantile enclosure and statistical model assumptions. Do not infer test choice or iid from data. Parameter conventions and one/two-sided alternative explicit. Data missing policy required.

## Individual operation contracts
### probability.finite_joint
- Kernel prerequisites: MAT-STA-0301, MAT-STA-0701.
- Admitted domain: Q.
- Arguments: supports:[Vec,Vec],mass:Mat,query:marginal|conditional|independence|sum|moments,indices optional.
- Payload: exact probabilities/moments,conditioning.
- Exact or independently derived acceptance key: fair independent Bernoulli sum1/4,1/2,1/4.
- Negative/adversarial cases: zero conditional.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### distribution.discrete
- Kernel prerequisites: MAT-STA-0102, MAT-STA-0302, MAT-STA-0401, MAT-STA-0502.
- Admitted domain: Q|R.
- Arguments: family:binomial|hypergeometric|poisson|geometric|negative_binomial,parameters,query:pmf|cdf|quantile|moments,k:Z optional,p:Q optional,width:Q optional.
- Payload: Q or exact symbolic or certified enclosure,quantile endpoint.
- Exact or independently derived acceptance key: hypergeom N5,K2,n2 p(k1)=3/5.
- Negative/adversarial cases: wrong failures/trials, fractional k.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### distribution.continuous
- Kernel prerequisites: MAT-STA-0303, MAT-STA-0501, MAT-STA-0601.
- Admitted domain: R.
- Arguments: family:uniform|exponential|normal|student_t|chi_square|F,parameters,query:cdf|survival|quantile|moments,x:Q optional,p:Q optional,width:Q.
- Payload: exact/enclosure,tail_accuracy,domain.
- Exact or independently derived acceptance key: F(2,2) CDF3=3/4.
- Negative/adversarial cases: wrong df or tail precision.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### statistics.describe
- Kernel prerequisites: MAT-STA-0504, MAT-STA-0305.
- Admitted domain: Q.
- Arguments: data:Vec,weights:Vec optional,weight_kind:S,quantile_p:Q optional,missing_policy:S.
- Payload: mean,var convention,quantiles,cov/corr optional.
- Exact or independently derived acceptance key: [1,2,3,4] median5/2.
- Negative/adversarial cases: sample/population conflation.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### statistics.regression
- Kernel prerequisites: MAT-STA-0402, MAT-STA-0703, MAT-STA-0704.
- Admitted domain: Q|R.
- Arguments: design:Mat,response:Vec,kind:least_squares|weighted|penalized_logistic,weights:Vec optional,penalty:Q optional.
- Payload: coefficients exact/affine/enclosure,residual/loss,rank,assumptions.
- Exact or independently derived acceptance key: line x=0,1,2 y=1,2,2 intercept7/6,slope1/2.
- Negative/adversarial cases: rank deficient or λ0.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### statistics.test
- Kernel prerequisites: MAT-STA-0403, MAT-STA-0503, MAT-STA-0602.
- Admitted domain: Q|R.
- Arguments: kind:binomial|fisher|one_sample_t|paired_t|pooled_t|welch,typed data,null:Q,alternative:S,alpha:Q,model:S,width:Q.
- Payload: statistic,df?,p_value,decision,assumptions.
- Exact or independently derived acceptance key: Fisher [[2,0],[0,2]] two-sided1/3.
- Negative/adversarial cases: round df or unsupported tails.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.

### statistics.anova
- Kernel prerequisites: MAT-STA-0305, MAT-STA-0601.
- Admitted domain: Q|R.
- Arguments: groups:[Vec],model:S,alpha:Q,width:Q.
- Payload: SSB,SSW,SST,df,F,p?,assumptions.
- Exact or independently derived acceptance key: [1,2],[3,4] F8,df1,2.
- Negative/adversarial cases: zero within variance.
- Exposure: shared typed Rust request/response, CLI operation --json via stdin, Python operation_json and optional typed wrapper. Never calculate result in adapter.


## Source and proposed exclusive ownership
Current source anchors: kernel problem_result.rs and wire.rs, frontend problem.rs, CLI lib.rs and Python lib.rs, CLI/PARITY.md and Python README; exact excerpts read during coordinator pass. Confirm actual integration paths before editing.
- crates/frontend/src/operation.rs (proposed path)
- crates/kernel/src/problem_result/operation_registry.rs (proposed path)
- crates/cli/src/operation.rs (proposed path)
- crates/python/src/operation.rs (proposed path)
- crates/cli/tests/mat_api_0615.rs (proposed path)
- crates/python/tests/mat_api_0615.py (proposed path)
- crates/cli/PARITY.md (existing at pinned tree)
- crates/python/README.md (existing at pinned tree)

## Acceptance
Use one bounded canonical fixture per listed positive and negative key, plus wrong domain, malformed schema, unknown field/op, duplicate field, oversized scalar/shape/output, forged evidence and explicit resource failure. Compare Rust semantic payload with CLI JSON and installed Python wheel; check source conditions, exact/approximate classification, complete/partial/empty and actual achieved width, no text scraping. Existing route regressions must pass. No independent mathematical result from adapter. Documentation shows actual supported operations and limitations; unsupported entries not advertised. Run actual cargo fmt/check/clippy/test --workspace, existing Python wheel tests, exact-head CI and independent review; report unrun checks. Keys here are coordinator-derived, not executed. No deployment or publishing.

## Research
- ALG-041: [wire contracts](../../research/19_INPUT_OUTPUT_SYSTEMS.md)
- ALG-078: [typed parsing/wire](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- ALG-080: [independent teaching/answer evidence](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)

## v2 — independent operation slices and family integration
The implementation obligations above are now decomposed into individual child tasks: MAT-API-2073, MAT-API-2074, MAT-API-2075, MAT-API-2076, MAT-API-2077, MAT-API-2078, MAT-API-2079. This parent is a family integration task, not another duplicate implementation. Each child can be separately admitted/assigned after its own kernel and shared adapter prerequisites; it does not depend on this parent. After all child tasks have verified integration, check shared registry uniqueness, schema/domain/legacy compatibility, full family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resource behavior. Record actual evidence and remaining unsupported scope. Original operation specifications remain authoritative historical design evidence. No duplicate kernel or adapter implementation in this parent.
