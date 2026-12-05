# Implementation gap register

Implementation revision: `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`. Source-backed interim audit; not a completed independent validation.

## GAP-001 — CORE-DOMAIN

Original-source preservation and assumption/branch semantics beyond admitted forms. Audit all lowering callers; define branch-sensitive conditions before extending transformations. Related risk: RISK-001. Status: bounded/missing portion or validation gap; not a confirmed defect.

## GAP-002 — EQ-POLYNOMIAL

Complete arbitrary-degree real/complex solution representations. Keep partial factors separate from roots; add exact algebraic representation and completeness proof. Related risk: RISK-007. Status: bounded/missing portion or validation gap; not a confirmed defect.

## GAP-003 — ALG-GROEBNER

General polynomial system solution extraction. Certified ideal computation is not a general equation-system solver; define dimensionality and domain handling. Related risk: RISK-007. Status: bounded/missing portion or validation gap; not a confirmed defect.

## GAP-004 — TRIG-PERIODIC

General exact inverse-angle representation and solution families. Admit only certified principal and periodic results until representation extended. Related risk: RISK-008. Status: bounded/missing portion or validation gap; not a confirmed defect.

## GAP-005 — CALC-INT-PF

Arbitrary repeated/irreducible pole and general rational integration. Extend verified decomposition, primitives and domain components; no blanket claim. Related risk: RISK-008. Status: bounded/missing portion or validation gap; not a confirmed defect.

## GAP-006 — CALC-INT-ANALYTIC

General symbolic integration and full checked traces. Specify exact strategy bounds and certificates; no post-hoc derivations. Related risk: RISK-002. Status: bounded/missing portion or validation gap; not a confirmed defect.

## GAP-007 — TEACH-RECORDS

Independent educational rule coverage for every exposed strategy. Typed local rule checks and trace-to-result source binding. Related risk: RISK-002. Status: bounded/missing portion or validation gap; not a confirmed defect.

## GAP-008 — CORE-BUDGET

End-to-end resource accounting and external isolation. Measure independently and audit allocations; service isolation separate. Related risk: RISK-005. Status: bounded/missing portion or validation gap; not a confirmed defect.

## GAP-009 — LIN-VECTOR

Verify public CLI/Python exposure and structured result parity. Trace callers; add only if confirmed inaccessible. Related risk: RISK-009. Status: bounded/missing portion or validation gap; not a confirmed defect.

## GAP-010 — API-RESULT

Full cross-interface parity and stable schemas. Enumerate all routes and compare exact outcome/domain/trace contracts. Related risk: RISK-009. Status: bounded/missing portion or validation gap; not a confirmed defect.

## GAP-011 — EQ-SOURCE

Independent adversarial correctness and completeness evidence. Independent keys and generated cases; separate source restrictions and roots. Related risk: RISK-003. Status: bounded/missing portion or validation gap; not a confirmed defect.

## GAP-012 — ANA-RADICAL

General symbolic/nested radical normalization. Preserve sign/branch conditions and independent exact certificates. Related risk: RISK-001. Status: bounded/missing portion or validation gap; not a confirmed defect.
