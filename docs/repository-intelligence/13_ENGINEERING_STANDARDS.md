# Engineering standards

Audited implementation revision: `3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50`. Status: initial source-backed checkpoint, not a complete validation.

[CONTRIBUTING.md](https://github.com/RezSat/mathematishia/blob/3b4526bb12b9ce55daaeb2a42f35b80ee29b2f50/CONTRIBUTING.md) narrow changes, deterministic behavior, mathematical assumptions, invariant/property tests, no hidden global state, benchmark before optimization, compatible provenance/licensing, concise imperative commit subjects without Conventional Commit prefixes, one PR per issue, keep branches current, delete after merge, no published history rewrite. User-facing math requires independently checked results, domain-aware input, CLI and Python, positive/refusal tests and documentation; internal APIs need not have commands. #6 historical rules explicitly isolate ownership, shared integration edits and one-at-a-time merging. New coordinator should preserve standards but not reactivate retired registry #145.
