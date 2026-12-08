# MAT-API-1205 — Geometry, visualization, notation, code export and teaching — Rust/CLI/Python parity

v1 | specification_drafted | issue #185 | high risk | baseline 2671d5a6ff70659cfa9ead17e87272e358b18090. Dependencies: MAT-AUD-0001, MAT-SEM-0001, MAT-VER-0001, MAT-API-0601, MAT-GEO-1201, MAT-VIS-1201, MAT-IO-1201, MAT-IO-1202, MAT-EDU-1201, MAT-EDU-1202, MAT-EDU-1203. Proposed operations only.

## Operation-level instructions
### geometry.voronoi_clipped
Kernel MAT-GEO-1201; domain Q; request sites:[Vec],clip_polygon:[Vec]; response cells,shared_boundaries,halfplane_certificate.
Fixture/refusal: sites(0,0),(2,0), B=[0,2]×[0,1]: split x=1, areas1 each. One site all B. Reject lost tie boundary or distance comparison via float.

### visualization.parametric_certified
Kernel MAT-VIS-1201; domain R; request coordinates:[Poly,Poly],interval:Interval,tolerance:Q; response segments,deviation_bounds,intersection_status.
Fixture/refusal: γ(t)=(t²,t³),[-1,1], stationary0 cusp, injective each side, y strictly increasing except0. γ(t)=(t²,0) retraces, overlapping cells cannot claim simple. Reject chord error from sample only.

### notation.token_box_candidates
Kernel MAT-IO-1201; domain structured; request page:{width:N,height:N},tokens:[TokenBox],domain:S; response candidate_requests,span_provenance,ambiguity_status.
Fixture/refusal: x followed by high-right 2 candidates x² vs x*2 if uncertain, expose both; stacked 1/bar/2 ->1/2; ambiguous minus vs fraction, require choice. Reject out-of-page box, malformed alternatives, silently dropping symbol.

### expression.export_ir
Kernel MAT-IO-1202; domain structured; request source:E,variables:[S],target:ir|rust|python,domain:S; response typed_ir_or_code,guard_and_equivalence_certificate.
Fixture/refusal: (x+1)^2+(x+1) shares x+1, result5 at x1? (2)^2+2=6; verify6. x/x guard x≠0 preserved despite CSE. Reject identifier code injection and generated f64 labeled exact.

### education.matrix_steps
Kernel MAT-EDU-1201; domain Q; request matrix:Mat,rhs:Vec optional,method:rref|determinant,proposed_step optional; response checked_steps,solution_or_det,trace_status.
Fixture/refusal: [[1,2|3],[2,4|6]] R2−2R1 ->zero row, affine x=3−2t,y=t. Swapping two rows flips det. Scale by0 invalid. Reject row ops on coefficient part only without rhs.

### education.calculus_methods
Kernel MAT-EDU-1202; domain R; request problem:E,kind:derivative|limit|integral,methods:[S] optional,max_steps:N; response verified_result,methods_and_checked_steps,trace_status.
Fixture/refusal: ∫2x cos(x²) dx=sin(x²), substitution u=x²; ∫x e^x via parts=(x−1)e^x; derivative x² sin x product; sin x/x limit1 not value at0. Reject missing du factor or global equality of primitives across pole.

### education.curriculum_practice
Kernel MAT-EDU-1203; domain structured; request template:S,seed:Z,count:N,difficulty_constraints:TypedObject; response questions,separate_answer_key,verified_generation_status.
Fixture/refusal: chosen roots2,3 ->x²−5x+6, both expected; x² primitive x³/3+C, distractor x³ wrong; linear system singular draw rejected for unique template. Same seed/version exact replay.

## Implementation and acceptance
Follow [operation-wire-draft.md](../../contracts/operation-wire-draft.md). For each operation define strict exact structured types, explicit version/domain/variable order, reject extra/duplicate fields, invalid shape and oversized input before allocation. Verify untrusted evidence and source guards. Register after verified kernel integration only, preserve existing stable IDs. One Rust dispatcher and context; CLI JSON stdin and Python operation_json marshal only. Test each positive/negative fixture across native, installed CLI and Python; compare semantic status/payload/guards/completeness and enclosure inclusion, not display text. Test malformed and forged evidence, resource and legacy regression; actual cargo checks and release parity MAT-API-0622. Independent mathematical review required; no advertisement of unimplemented operations.

## Ownership
- crates/frontend/src/operation.rs
- crates/kernel/src/problem_result/operation_registry.rs
- crates/cli/src/operation.rs
- crates/python/src/operation.rs
- crates/cli/tests/mat_api_1205.rs
- crates/python/tests/mat_api_1205.py
- crates/cli/PARITY.md
- crates/python/README.md

## v2 — independent operation slices and family integration
Implementation obligations above are decomposed into child tasks: MAT-API-2255, MAT-API-2256, MAT-API-2257, MAT-API-2258, MAT-API-2259, MAT-API-2260, MAT-API-2261. Parent is family integration, not duplicate implementation. Each child may be separately admitted/assigned after its own kernel and shared adapter prerequisites, not this parent. After verified child integration, check shared registry uniqueness, schema/domain/legacy compatibility, family fixture corpus across installed Rust/CLI/Python, docs claims and cumulative resources. Record evidence and remaining unsupported scope. Original operation specs retained as design evidence. No duplicate kernel/adapter implementation in parent.
