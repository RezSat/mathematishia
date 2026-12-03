# Engineering contract

Mathematishia is a general-purpose native Rust CAS. Read CAPABILITIES.md,
ROADMAP.md and coordination/ENGINEERING_RULES.md before changing it.
The permanent coordination issue is https://github.com/RezSat/mathematishia/issues/6.
Work from the current verified base and the assigned GitHub issue; do not
infer authority from old chats. Follow explicit path ownership and dependencies.
External math systems are independent test oracles only, never runtime solvers,
fallbacks or step generators. Exact source domains and independent verification
are mandatory. A refusal is preferable to a wrong or unsupported answer.

Use professional, natural-language commit messages without Conventional Commit prefixes such as feat:, fix:, docs: or chore:. Prefer concise imperative descriptions of the actual engineering change. Write idiomatic Rust with minimal necessary comments, clean abstractions, meaningful names and no boilerplate or self-referential AI language. Make focused, reviewable commits, run formatting and tests before committing, and avoid unnecessary fixup commits. Preserve mathematical correctness, independent verification and explicit domain restrictions. Do not sacrifice clarity or safety merely to make the code look human-written.
