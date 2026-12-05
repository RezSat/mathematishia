# Test and benchmark audit

Revision: `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`.

121 separate source test files inspected and indexed; 873 lexical test declarations and 3702 assertion sites. These counts are not executed test totals; parameterization, inline tests and lexical detection differ. Exact names, lines and source assertions are in test_inventory.json and the nine inventories/test_symbols batches.

## Fixture accounting

| Corpus | Rows | Expected classification counts |
|---|---:|---|
| user_questions.tsv | 170 | solved: 116; unsupported: 26; partial: 11; domain: 6; resource: 2; invalid: 9 |
| school_breadth.tsv | 292 | typed_calculation: 248; typed_formula: 44 |
| school_breadth_partial.tsv | 25 | headerless_rows: 25 |
| school_routed.tsv | 255 | complete: 214; undefined: 2; no_solutions: 11; all_admissible: 2; conditional: 20; refused: 3; formula: 3 |
| solution_v2_public.tsv | 150 | complete: 123; conditional: 27 |
| solution_v2_adversarial.tsv | 53 | complete: 12; no_solutions: 17; refused: 2; partial: 1; unsupported: 9; undefined: 9; input_refusal: 3 |
| wave2_held_out.tsv | 126 | solved: 96; refused: 26; partial: 4 |
| wave3_w19 | 121 | complete: 88; undefined: 3; no_solutions: 10; conditional: 8; refused: 9; partial: 3 |

The 203 unified v2 public/adversarial fixtures are 200 valid and 3 input-refusal fixtures, not 203 solved problems. Public/held-out labels are repository provenance, not proof of secret or randomly sampled independent data. Do not add overlapping corpora as unique coverage. Partial school breadth is headerless (25 rows).

## Actual historical execution

[Exact-head CI run 47514219788](https://github.com/RezSat/mathematishia/actions/runs/47514219788): seven successful jobs. Ubuntu and Windows Rust logs each report 1,023 passed, zero failed, zero ignored across 120 test-summary lines. Each of five Python packaging jobs reports 107 tests. The compiled_solution_v2_independent_benchmark passed on both Rust platforms. These are historical GitHub executions verified by retrieving logs, not a new audit run. Job IDs in test_inventory.json. No independent timing or build reproduced: sandbox GitHub DNS and Rust toolchain unavailable; authorized desktop did not respond.

## Coverage review still needed

Examine expected keys independently, distinguish answer checks from status/rendering checks, evaluate domain exclusion and completeness assertions, run adversarial oracle cases and deterministic metamorphic tests, audit inline tests and property generators, and measure per-capability timing/resource refusal. A lexical assertion match is not mathematical proof.
