# Unverified findings and regression candidates

Implementation revision: `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`. Source-backed interim audit; not a completed independent validation.

## CASE-001 — CORE-DOMAIN

Input: `0*(1/x), x=0`.

Raw Expr zero annihilation may erase x≠0; compare source-bound and raw construction. Expect strict source rejects x=0, not a public defect claim. Status: unexecuted; not a claim of failure.

## CASE-002 — EQ-SOURCE

Input: `(x²-1)/(x-1)=2`.

No admissible solution; cancelled candidate x=1 excluded. Status: unexecuted; not a claim of failure.

## CASE-003 — ROOT-BRACKET

Input: `(x-1)² on [0,2]`.

No sign change despite root; refusal/not-bracketed is correct, no exhaustive no-root claim. Status: unexecuted; not a claim of failure.

## CASE-004 — EQ-POLYNOMIAL

Input: `x⁴-1=0 over R and C`.

R roots ±1; C roots ±1,±i. Partial is valid when explicit; factor count not root count. Status: unexecuted; not a claim of failure.

## CASE-005 — INEQ-RATIONAL

Input: `(x-1)²/(x-2)>0`.

Expected (2,∞); zero at 1 does not flip sign; pole 2 excluded. Status: unexecuted; not a claim of failure.

## CASE-006 — CALC-INT-PF

Input: `1/(x-1)²`.

Primitive -1/(x-1), domain x≠1; derivative identity on each component. Status: unexecuted; not a claim of failure.

## CASE-007 — TEACH-RECORDS

Input: `Remove or reorder a nontrivial record in a checked trace`.

Mutation should fail; independent truth of original record is a separate obligation. Status: unexecuted; not a claim of failure.

## CASE-008 — TRIG-PERIODIC

Input: `tan(x)=0`.

x=kπ; poles π/2+kπ excluded; check family parameter and completeness. Status: unexecuted; not a claim of failure.

## CASE-009 — SEQ-EXACT

Input: `GP a=3,r=1,n=0 and n=4`.

Empty prefix sum 0; four terms sum 12; zero-based term request refused. Status: unexecuted; not a claim of failure.

## CASE-010 — LIN-VECTOR

Input: `dot([1,2],[3,4]) and mismatched length`.

Expected 11 and typed refusal; test exact context bounds. Status: unexecuted; not a claim of failure.
