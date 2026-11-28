# Comment listing: crates/jit/src/validation/strictness.rs

| line | text (first 80 chars) | decision | category or delete reason |
|------|-----------------------|----------|---------------------------|
| 1 | `//! Global validation strictness: the enforcement modulator layered on top of` | keep | orientation |
| 2 | `//! each rule's per-rule \`enforce\` flag and \`severity\`.` | keep | orientation |
| 7 | `    /// Repository-wide enforcement modulator from \`[validation].strictness\`.` | keep | contract |
| 23 | `    /// Level applied when \`[validation]\` omits \`strictness\`.` | keep | contract |
| 26 | `    /// Whether a violation from a rule with the given per-rule \`enforce\` flag and` | keep | contract |
| 27 | `    /// \`severity\` blocks the write or transition under this strictness level.` | keep | contract |
| 28 | `    ///` | keep | contract |
| 29 | `    /// This is the ONE modulated decision shared by every enforcement choke` | keep | invariant |
| 30 | `    /// point. It reads — never mutates — the rule's \`enforce\` and \`severity\`:` | keep | contract |
| 31 | `    ///` | keep | contract |
| 32 | `    /// - [\`Strictness::Strict\`] blocks on any reported violation (a` | keep | contract |
| 33 | `    ///   [\`Severity::Off\`] rule reports nothing and so never reaches here).` | keep | contract |
| 34 | `    /// - [\`Strictness::Loose\`] blocks only when the rule enforces AND its` | keep | contract |
| 35 | `    ///   severity is [\`Severity::Error\`].` | keep | contract |
| 36 | `    /// - [\`Strictness::Permissive\`] never blocks.` | keep | contract |

The leak check ran from `.agents/skills/jit-execution-lead/scripts/check-leak-into-main.sh` and reported the main tree differs from its pre-dispatch snapshot: `AGENTS.md`, `dev/index.md`, and `packages/sim-research/assets/regions/agents-profile-guidance.md` were missing compared with that snapshot. This file has no changes.

kept: 15, deleted: 0, not-a-comment: 0