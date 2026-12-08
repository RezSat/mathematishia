# MAT-NTH-1002 — Gaussian integer Euclidean gcd and Bezout certificates

v1 | specification_drafted | number_theory | issue #185 | high risk | source baseline 35a70963130ca49beca2fb3de0117ff974a65898. Prerequisites: MAT-AUD-0001, MAT-SEM-0001, MAT-ALG-0001, MAT-VER-0001, MAT-NTH-0201, MAT-NTH-0202. Owner manages implementation. Extended scope X-054.

## Mathematical contract and implementation algorithm
z=a+bi integer pair, norm a²+b². For w≠0 compute exact rational z conj(w)/norm(w), round real/imag independently nearest integer ties even, q; r=z−qw. Verify norm(r)≤norm(w)/2<norm(w), Euclidean termination. Extended recurrence maintains Bezout pairs. Normalize gcd by unique unit among ±1,±i to real>0,imag≥0; zero gcd for both zero; scale coefficients too. Verify divides both, Bezout and canonical normalization. Modular inverse only gcd unit and congruence verified. No factorization claim. Bit/work cap.

## Derived acceptance keys and adversarial tests
gcd(2,1+i)=1+i; gcd(3,2+i)=1; (3+4i)/(1+i) rounded quotient4, remainder−1. Reject zero divisor and wrong unit scaling.

## Proposed public route
number_theory.gaussian_gcd (Z): left:GaussianInteger,right:GaussianInteger -> gcd,bezout_left,bezout_right,division_trace. Not a registered API. Native Rust authority with shared CLI/Python transport; review exact schemas and current registration before implementation.

## Source and ownership
Reconcile pinned source before edits; reuse existing exact/verified types and checked evaluation context. Proposed paths do not establish absence of existing behavior.
- crates/kernel/src/gaussian_integer.rs (proposed)
- crates/kernel/tests/gaussian_integer_nth_1002.rs (proposed)
- crates/kernel/src/lib.rs (existing)

## Completion and acceptance
Private checked constructors; bind certificate to original input, domain and guards. Distinguish exact, conditional, certified enclosure, partial, unsupported, undefined, invalid and resource; no tolerance as exact equality. Shared cumulative budget includes verification; preflight scalar, shape, exponent, term, proof/output size. Caps are proposals subject to existing limits and review. Native Rust only, no external CAS/LLM or unapproved dependency. Test positive and negative keys, unseen independent fixtures, degenerate/metamorphic cases and forged certificate; actual cargo fmt/check/clippy/test --workspace, installed CLI/Python parity and release tests, exact-head CI and post-merge evidence. Record unavailable checks. Independent mathematical review mandatory; derived keys not executed tests. No readiness promotion.

## Research anchors
- ALG-033: [exact modular arithmetic and CRT](../../research/15_ADVANCED_MATHEMATICS.md)
- ALG-047: [exact scalar efficiency and safe root extraction](../../research/29_DOMAIN_LOGIC_AND_PROVENANCE.md)
- ALG-077: [integer equations, finite groups and graph algorithms](../../research/38_REMAINING_DOMAIN_ALGORITHMS.md)
- [Owner scope](../../contracts/task-library-owner-scope.md)
