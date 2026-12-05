# Repository intelligence index

Implementation revision: `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`. Audit status: PARTIAL — inventory and selected deep reviews complete, independent validation and exhaustive semantic audit outstanding.

Start at 01, 23 and 24. All 25 numbered documents and 13 top-level JSON registries are present, plus detailed source, test and historical index batches. All findings refer to the pinned implementation SHA. The complete list is in audit_manifest.json.

## Document navigation

- [00_REPOSITORY_INTELLIGENCE_INDEX.md](00_REPOSITORY_INTELLIGENCE_INDEX.md)
- [01_VERIFIED_BASELINE.md](01_VERIFIED_BASELINE.md)
- [02_REPOSITORY_STRUCTURE.md](02_REPOSITORY_STRUCTURE.md)
- [03_CRATE_AND_MODULE_INVENTORY.md](03_CRATE_AND_MODULE_INVENTORY.md)
- [04_MATHEMATICAL_CAPABILITY_AUDIT.md](04_MATHEMATICAL_CAPABILITY_AUDIT.md)
- [05_MATHEMATICAL_REPRESENTATIONS.md](05_MATHEMATICAL_REPRESENTATIONS.md)
- [06_INTERNAL_ALGORITHM_CATALOG.md](06_INTERNAL_ALGORITHM_CATALOG.md)
- [07_DOMAIN_AND_ASSUMPTION_AUDIT.md](07_DOMAIN_AND_ASSUMPTION_AUDIT.md)
- [08_PROOF_AND_VERIFICATION_AUDIT.md](08_PROOF_AND_VERIFICATION_AUDIT.md)
- [09_TEACHING_ENGINE_AUDIT.md](09_TEACHING_ENGINE_AUDIT.md)
- [10_PARSER_AND_INPUT_AUDIT.md](10_PARSER_AND_INPUT_AUDIT.md)
- [11_PUBLIC_INTERFACE_MATRIX.md](11_PUBLIC_INTERFACE_MATRIX.md)
- [12_TEST_AND_BENCHMARK_AUDIT.md](12_TEST_AND_BENCHMARK_AUDIT.md)
- [13_ENGINEERING_STANDARDS.md](13_ENGINEERING_STANDARDS.md)
- [14_COMMIT_AND_PR_CONVENTIONS.md](14_COMMIT_AND_PR_CONVENTIONS.md)
- [15_CI_BUILD_AND_RELEASE_AUDIT.md](15_CI_BUILD_AND_RELEASE_AUDIT.md)
- [16_ISSUE_AND_PR_RECONCILIATION.md](16_ISSUE_AND_PR_RECONCILIATION.md)
- [17_DEPENDENCY_AND_OWNERSHIP_MAP.md](17_DEPENDENCY_AND_OWNERSHIP_MAP.md)
- [18_TECHNICAL_DEBT_AND_RISKS.md](18_TECHNICAL_DEBT_AND_RISKS.md)
- [19_CONFIRMED_DEFECTS.md](19_CONFIRMED_DEFECTS.md)
- [20_UNVERIFIED_FINDINGS.md](20_UNVERIFIED_FINDINGS.md)
- [21_ARCHITECTURAL_DECISION_REQUIREMENTS.md](21_ARCHITECTURAL_DECISION_REQUIREMENTS.md)
- [22_IMPLEMENTATION_GAP_REGISTER.md](22_IMPLEMENTATION_GAP_REGISTER.md)
- [23_COORDINATOR_HANDOFF.md](23_COORDINATOR_HANDOFF.md)
- [24_AUDIT_CHECKPOINT.md](24_AUDIT_CHECKPOINT.md)

## Machine-readable registries

- [architectural_risk_registry.json](architectural_risk_registry.json)
- [audit_manifest.json](audit_manifest.json)
- [capability_inventory.json](capability_inventory.json)
- [defect_registry.json](defect_registry.json)
- [existing_work_registry.json](existing_work_registry.json)
- [file_ownership_map.json](file_ownership_map.json)
- [implementation_gap_registry.json](implementation_gap_registry.json)
- [internal_algorithm_catalog.json](internal_algorithm_catalog.json)
- [mathematical_dependency_graph.json](mathematical_dependency_graph.json)
- [public_interface_matrix.json](public_interface_matrix.json)
- [repository_manifest.json](repository_manifest.json)
- [source_inventory.json](source_inventory.json)
- [test_inventory.json](test_inventory.json)

Detailed indices live under inventories/. Lexical symbols/imports and assertion sites are not compiler-resolved calls or verified mathematical claims. Historical CI is direct execution evidence from GitHub logs, not an independent audit rerun. No confirmed defect is asserted. Do not treat the audit as complete or the old #6 queue as active.
