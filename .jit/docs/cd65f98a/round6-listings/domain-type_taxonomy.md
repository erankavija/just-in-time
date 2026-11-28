# crates/jit/src/domain/type_taxonomy.rs — round 6 listing (cd65f98a)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Audited type_taxonomy.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-cd65f98a-domain-type-taxonomy/crates/jit/src/domain/type_taxonomy.rs`). Line numbers are from the input file. A † marks a restored line and gives its final number. Homes use final line numbers and are relative to `crates/jit/src/`, except `docs/` paths, which are relative to the repository root.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | ``//! Pure validation of configured issue-type labels and their membership labels;`` | keep | orientation | — |
| 2 | ``//! graph containment is handled by [`crate::graph::hierarchy`]. Dependencies ar`` | keep | orientation | — |
| 3 | ``//! restricted by type: any issue may depend on any other.`` | keep | orientation | — |
| 29 | ``/// Validation warnings (soft constraints that don't block operations).`` | delete | Write-enforcement policy is defined at the rule boundary | `declarations/rules.rs:860` |
| 32 | ``/// A strategic type issue (epic, milestone) is missing its identifying label`` | delete | Repeats the check’s contract | `domain/type_taxonomy.rs:206` |
| 38 | ``/// A leaf-level issue (task) has no parent association labels`` | delete | Repeats the check’s contract | `domain/type_taxonomy.rs:236` |
| 45 | ``/// Errors that can occur during configuration validation.`` | delete | Paraphrases the enum name | restates |
| 55 | ``/// Defines the hierarchy levels and their associated membership label namespace`` | delete | Summarizes the fields | restates |
| 53† | ``/// Map of type name to its level (1 = highest, higher numbers = lower)`` | keep | invariant | — |
| 60 | ``/// Map of type name to its membership label namespace`` | delete | Repeats the declared mapping | `domain/types.rs:2686` |
| 65 | ``/// A hierarchy with no types and no membership associations, held by a`` | delete | Repeats the absent-configuration case | `docs/reference/configuration.md:115` |
| 66 | ``/// repository whose `config.toml` declares no `[type_hierarchy]`.`` | delete | Repeats the absent-configuration case | `docs/reference/configuration.md:115` |
| 67 | ``///`` | delete | Removed paragraph separator | restates |
| 68 | ``/// Every query over it resolves nothing: no type is known, no level is`` | delete | Repeats the absent-configuration behavior | `docs/reference/configuration.md:115` |
| 69 | ``/// deepest, and no type is strategic, so the validations keyed on the`` | delete | Repeats the absent-configuration behavior | `docs/reference/configuration.md:115` |
| 70 | ``/// hierarchy report nothing.`` | delete | Overbroad claim about direct calls. Repository rule behavior is documented at the configuration boundary | `docs/reference/configuration.md:115` |
| 85 | ``/// # Errors`` | keep | contract | `domain/type_taxonomy.rs:74` |
| 86 | ``///`` | keep | contract, error-section formatting | `domain/type_taxonomy.rs:75` |
| 87 | ``/// Returns `ConfigError` if:`` | keep | contract | `domain/type_taxonomy.rs:76` |
| 88 | ``/// - Any type name is empty`` | keep | contract | `domain/type_taxonomy.rs:77` |
| 89 | ``/// - Any level is 0`` | keep | contract | `domain/type_taxonomy.rs:78` |
| 125 | ``/// This provides the reverse mapping: for each membership namespace, which type`` | delete | Misstates the iterator’s direction | `domain/type_taxonomy.rs:114` |
| 114† | ``/// Returns an iterator over all (type_name, namespace) pairs for membership lab`` | keep | contract | — |
| 159 | ``// deletion`` | delete | Names an adjacent recurrence term | restates |
| 160 | ``// insertion`` | delete | Names an adjacent recurrence term | restates |
| 162 | ``// substitution`` | delete | Names an adjacent recurrence term | restates |
| 170 | ``/// Returns the best match based on Levenshtein distance, or None if no reasonab`` | keep | contract | `domain/type_taxonomy.rs:159` |
| 171 | ``/// A match is considered reasonable if the distance is <= 3.`` | keep | contract | `domain/type_taxonomy.rs:160` |
| 201 | ``// An invalid type label format is caught by label validation.`` | keep | rationale | `domain/type_taxonomy.rs:190` |
| 217 | ``/// Validates that strategic types have their identifying labels.`` | keep | contract | `domain/type_taxonomy.rs:206` |
| 218 | ``///`` | delete | Removed paragraph separator | restates |
| 219 | ``/// Strategic types (epic, milestone) should have matching labels for identifica`` | delete | Repeats the identifying-label requirement | `domain/type_taxonomy.rs:206` |
| 220 | ``/// For example, an issue with `type:epic` should have an `epic:*` label.`` | delete | Repeats the configured namespace example | `graph/hierarchy.rs:466` |
| 221 | ``///`` | delete | Removed section separator | restates |
| 222 | ``/// # Arguments`` | delete | Heading for parameter paraphrases | restates |
| 223 | ``///`` | delete | Removed section separator | restates |
| 224 | ``/// * `config` - The hierarchy configuration`` | delete | Paraphrases the parameter | restates |
| 225 | ``/// * `issue` - The issue to validate`` | delete | Paraphrases the parameter | restates |
| 226 | ``///`` | delete | Removed section separator | restates |
| 227 | ``/// # Returns`` | delete | Heading for a repeated return description | restates |
| 228 | ``///`` | delete | Removed section separator | restates |
| 229 | ``/// A vector of warnings if strategic labels are missing`` | delete | Repeats the check’s condition and return type | `domain/type_taxonomy.rs:206` |
| 236 | ``// Find type label`` | delete | Narrates the next statement | restates |
| 239 | ``// No type label, handled by other validation`` | delete | Narrates the branch and assumes validation requires a type label | restates |
| 242 | ``// Check if this type has a membership namespace (strategic types do)`` | delete | Narrates the condition and assumes a membership association for every strategic type | restates |
| 244 | ``// Check if issue has a label in that namespace`` | delete | Narrates the next expression | restates |
| 262 | ``/// Validates that leaf-level issues have parent association labels.`` | keep | contract | `domain/type_taxonomy.rs:236` |
| 263 | ``///`` | delete | Removed paragraph separator | restates |
| 264 | ``/// Leaf-level issues (like tasks) should belong to higher-level organizational `` | delete | Repeats the grouping purpose of membership labels | `graph/hierarchy.rs:175` |
| 265 | ``/// (epics, milestones) for better tracking and strategic visibility.`` | delete | Gives generic workflow motivation for that grouping | `graph/hierarchy.rs:175` |
| 266 | ``///`` | delete | Removed section separator | restates |
| 267 | ``/// # Arguments`` | delete | Heading for parameter paraphrases | restates |
| 268 | ``///`` | delete | Removed section separator | restates |
| 269 | ``/// * `config` - The hierarchy configuration`` | delete | Paraphrases the parameter | restates |
| 270 | ``/// * `issue` - The issue to validate`` | delete | Paraphrases the parameter | restates |
| 271 | ``///`` | delete | Removed section separator | restates |
| 272 | ``/// # Returns`` | delete | Heading for a repeated return description | restates |
| 273 | ``///`` | delete | Removed section separator | restates |
| 274 | ``/// A vector of warnings if the issue is an orphaned leaf`` | delete | Repeats the check’s condition and return type | `domain/type_taxonomy.rs:236` |
| 281 | ``// Find type label`` | delete | Narrates the next statement | restates |
| 284 | ``// No type label, handled by other validation`` | delete | Narrates the branch and assumes validation requires a type label | restates |
| 287 | ``// Check if this is a leaf-level type`` | delete | Narrates the adjacent lookup and comparison | restates |
| 290 | ``// Unknown type, handled by other validation`` | keep | rationale | `domain/type_taxonomy.rs:250` |
| 293 | ``// Find the maximum level (lowest in hierarchy)`` | delete | Narrates the assignment and repeats level ordering | `domain/type_taxonomy.rs:53` |
| 296 | ``// Not a leaf type`` | delete | Paraphrases the branch condition | restates |
| 299 | ``// Check if it has any parent association labels`` | delete | Narrates the next expression | restates |
| 275† | ``/// Currently only generates fixes for unknown type labels with suggested replac`` | keep | contract | — |
| 421 | ``// swap is 2 operations`` | delete | Repeats the assertion’s expected result | restates |

## Part B

This table covers all 147 comment lines removed in the final diff against `c99fc88ee` and the three earlier removals restored during the audit. `Restates` includes headings and separators that carried no independent content. Where a removed line mixed an obsolete claim with a current contract, the home identifies the current contract.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 1 | ``//! The taxonomy of type labels and their levels, and validation against it.`` | home `domain/type_taxonomy.rs:1` |
| 2 | ``//!`` | restates |
| 3 | ``//! Pure domain code: the taxonomy comes from the `[type_hierarchy]` section of`` | home `config_manager.rs:64` |
| 4 | ``//! `.jit/config.toml`, carried here as a [`HierarchyConfig`]. Resolving the wor`` | home `domain/type_taxonomy.rs:67` for construction, `domain/type_taxonomy.rs:2` for containment |
| 5 | ``//! graph's containment structure is a separate concern living in`` | home `domain/type_taxonomy.rs:2` |
| 6 | ``//! [`crate::graph::hierarchy`].`` | home `domain/type_taxonomy.rs:2` |
| 7 | ``//!`` | restates |
| 8 | ``//! # CRITICAL: The Type Taxonomy is Orthogonal to the Dependency DAG`` | home `domain/type_taxonomy.rs:2` |
| 9 | ``//!`` | restates |
| 10 | ``//! This module validates **type labels only**. It does NOT validate dependencie`` | home `domain/type_taxonomy.rs:1` |
| 11 | ``//!`` | restates |
| 12 | ``//! ## Two Separate Concepts:`` | restates |
| 13 | ``//!`` | restates |
| 14 | ``//! 1. **Dependency DAG** (work sequencing - unrestricted):`` | home `domain/type_taxonomy.rs:3` |
| 15 | ``//!    - Expresses "what must complete before what"`` | home `graph/hierarchy.rs:222` |
| 16 | ``//!    - ✅ task → epic (task needs epic defined)`` | home `domain/type_taxonomy.rs:3` |
| 17 | ``//!    - ✅ epic → task (epic needs specific task done)`` | home `domain/type_taxonomy.rs:3` |
| 18 | ``//!    - ✅ milestone → task (milestone needs task completed)`` | home `domain/type_taxonomy.rs:3` |
| 19 | ``//!    - **NO RESTRICTIONS** - any issue can depend on any other for work flow`` | home `domain/type_taxonomy.rs:3` |
| 20 | ``//!`` | restates |
| 21 | ``//! 2. **Type Taxonomy** (organizational labels - future validation):`` | history |
| 22 | ``//!    - Expresses "what belongs to what" via labels (`epic:auth`, `milestone:v1`` | home `graph/hierarchy.rs:175` |
| 23 | ``//!    - ✅ task with `epic:auth` = task belongs to auth epic (future validation)`` | home `graph/hierarchy.rs:175` |
| 24 | ``//!    - ❌ epic with `task:xyz` = nonsensical (future validation)`` | history |
| 25 | ``//!    - **NOT YET IMPLEMENTED** - currently only validates type labels are know`` | history |
| 26 | ``//!`` | restates |
| 27 | ``//! ## Current Scope`` | restates |
| 28 | ``//!`` | restates |
| 29 | ``//! This module currently ONLY validates:`` | history |
| 30 | ``//! - Type labels exist and are known (`type:task` is valid, `type:taks` is typo`` | home `repository_state/default_rules.rs:35` for the known-type check |
| 31 | ``//! - Suggests fixes for unknown/typo type labels`` | home `domain/type_taxonomy.rs:159` |
| 32 | ``//!`` | restates |
| 33 | ``//! It does NOT:`` | restates |
| 34 | ``//! - Validate dependencies (dependencies are unrestricted by type)`` | home `domain/type_taxonomy.rs:3` |
| 35 | ``//! - Check organizational membership (future: via `epic:*`, `milestone:*` label`` | history |
| 43 | ``/// Represents a validation issue found in the repository.`` | restates |
| 46 | ``/// An issue has an unknown type label`` | restates |
| 54 | ``/// Represents a fix to apply to resolve a validation issue.`` | restates |
| 57 | ``/// Replace an unknown type with a suggested type`` | home `domain/type_taxonomy.rs:275` |
| 65 | ``/// Validation warnings (soft constraints that don't block operations).`` | home `declarations/rules.rs:860` |
| 68 | ``/// A strategic type issue (epic, milestone) is missing its identifying label`` | home `domain/type_taxonomy.rs:206` |
| 74 | ``/// A leaf-level issue (task) has no parent association labels`` | home `domain/type_taxonomy.rs:236` |
| 81 | ``/// Errors that can occur during configuration validation.`` | restates |
| 91 | ``/// Configuration for issue type hierarchy.`` | restates |
| 92 | ``///`` | restates |
| 93 | ``/// Defines the hierarchy levels and their associated membership label namespace`` | restates |
| 96 | ``/// Map of type name to its level (1 = highest, higher numbers = lower)`` | restore at `domain/type_taxonomy.rs:53` |
| 99 | ``/// Map of type name to its membership label namespace`` | home `domain/types.rs:2686` |
| 100 | ``/// e.g., "epic" -> "epic" means type:epic uses epic:* labels`` | home `graph/hierarchy.rs:466` |
| 101 | ``/// e.g., "release" -> "milestone" means type:release uses milestone:* labels`` | home `docs/reference/labels.md:609` |
| 106 | ``/// A hierarchy with no types and no membership associations, held by a`` | home `docs/reference/configuration.md:115` |
| 107 | ``/// repository whose `config.toml` declares no `[type_hierarchy]`.`` | home `docs/reference/configuration.md:115` |
| 108 | ``///`` | restates |
| 109 | ``/// Every query over it resolves nothing: no type is known, no level is`` | home `docs/reference/configuration.md:115` |
| 110 | ``/// deepest, and no type is strategic, so the validations keyed on the`` | home `docs/reference/configuration.md:115` |
| 111 | ``/// hierarchy report nothing.`` | home `docs/reference/configuration.md:115` for repository rule behavior |
| 119 | ``/// Builds a hierarchy from the repository's type and membership declarations.`` | restates |
| 127 | ``/// Creates a new hierarchy configuration from a map of type names to levels.`` | restates |
| 128 | ``///`` | restates |
| 129 | ``/// # Arguments`` | restates |
| 130 | ``///`` | restates |
| 131 | ``/// * `types` - Map of type names to hierarchy levels`` | restates |
| 132 | ``/// * `label_associations` - Map of type names to membership label namespaces`` | home `domain/types.rs:2686` |
| 133 | ``///`` | restates |
| 158 | ``/// Returns the level of a type, or None if the type is not in the hierarchy.`` | restates |
| 163 | ``/// Returns true if the type is in the hierarchy.`` | restates |
| 168 | ``/// Returns an iterator over all types in the hierarchy.`` | restates |
| 173 | ``/// Returns the membership label namespace for a type, if configured.`` | restates |
| 178 | ``/// Returns an iterator over all (type_name, namespace) pairs for membership lab`` | restore at `domain/type_taxonomy.rs:114` |
| 179 | ``///`` | restates |
| 180 | ``/// This provides the reverse mapping: for each membership namespace, which type`` | home `domain/type_taxonomy.rs:114` for the actual tuple order |
| 186 | ``/// Calculates the Levenshtein distance between two strings.`` | restates |
| 187 | ``///`` | restates |
| 188 | ``/// Used for finding the closest matching type when an unknown type is encounter`` | home `domain/type_taxonomy.rs:159` |
| 217 | ``// deletion`` | restates |
| 218 | ``// insertion`` | restates |
| 220 | ``// substitution`` | restates |
| 228 | ``/// Finds the closest matching type for an unknown type name.`` | home `domain/type_taxonomy.rs:159` |
| 229 | ``///`` | restates |
| 254 | ``/// Detects all hierarchy validation issues for a given issue.`` | restates |
| 255 | ``///`` | restates |
| 256 | ``/// This function checks:`` | restates |
| 257 | ``/// 1. Whether the issue has a valid type label`` | home `repository_state/default_rules.rs:35` for the known-type check |
| 258 | ``///`` | restates |
| 259 | ``/// Note: Type hierarchy is orthogonal to the dependency DAG. Dependencies can f`` | home `domain/type_taxonomy.rs:2` |
| 260 | ``/// direction regardless of type. The hierarchy only validates type labels are k`` | home `domain/type_taxonomy.rs:3` for dependency direction |
| 261 | ``///`` | restates |
| 262 | ``/// # Arguments`` | restates |
| 263 | ``///`` | restates |
| 264 | ``/// * `config` - The hierarchy configuration`` | restates |
| 265 | ``/// * `issue_id` - The ID of the issue to validate`` | restates |
| 266 | ``/// * `labels` - The labels of the issue`` | restates |
| 267 | ``///`` | restates |
| 268 | ``/// # Returns`` | restates |
| 269 | ``///`` | restates |
| 270 | ``/// A vector of validation issues found (empty if no issues)`` | restates |
| 278 | ``// Check if issue has a type label`` | restates |
| 280 | ``// Type hierarchy is orthogonal to the dependency DAG, so dependencies are not c`` | home `domain/type_taxonomy.rs:2` |
| 297 | ``///`` | restates |
| 298 | ``/// Strategic types (epic, milestone) should have matching labels for identifica`` | home `domain/type_taxonomy.rs:206` |
| 299 | ``/// For example, an issue with `type:epic` should have an `epic:*` label.`` | home `graph/hierarchy.rs:466` |
| 300 | ``///`` | restates |
| 301 | ``/// # Arguments`` | restates |
| 302 | ``///`` | restates |
| 303 | ``/// * `config` - The hierarchy configuration`` | restates |
| 304 | ``/// * `issue` - The issue to validate`` | restates |
| 305 | ``///`` | restates |
| 306 | ``/// # Returns`` | restates |
| 307 | ``///`` | restates |
| 308 | ``/// A vector of warnings if strategic labels are missing`` | home `domain/type_taxonomy.rs:206` |
| 315 | ``// Find type label`` | restates |
| 318 | ``// No type label, handled by other validation`` | restates |
| 321 | ``// Check if this type has a membership namespace (strategic types do)`` | restates |
| 323 | ``// Check if issue has a label in that namespace`` | restates |
| 342 | ``///`` | restates |
| 343 | ``/// Leaf-level issues (like tasks) should belong to higher-level organizational `` | home `graph/hierarchy.rs:175` |
| 344 | ``/// (epics, milestones) for better tracking and strategic visibility.`` | home `graph/hierarchy.rs:175` for the grouping purpose |
| 345 | ``///`` | restates |
| 346 | ``/// # Arguments`` | restates |
| 347 | ``///`` | restates |
| 348 | ``/// * `config` - The hierarchy configuration`` | restates |
| 349 | ``/// * `issue` - The issue to validate`` | restates |
| 350 | ``///`` | restates |
| 351 | ``/// # Returns`` | restates |
| 352 | ``///`` | restates |
| 353 | ``/// A vector of warnings if the issue is an orphaned leaf`` | home `domain/type_taxonomy.rs:236` |
| 360 | ``// Find type label`` | restates |
| 363 | ``// No type label, handled by other validation`` | restates |
| 366 | ``// Check if this is a leaf-level type`` | restates |
| 372 | ``// Find the maximum level (lowest in hierarchy)`` | home `domain/type_taxonomy.rs:53` |
| 375 | ``// Not a leaf type`` | restates |
| 378 | ``// Check if it has any parent association labels`` | restates |
| 396 | ``/// Generates fixes for validation issues.`` | restates |
| 397 | ``///`` | restates |
| 398 | ``/// Currently only generates fixes for unknown type labels with suggested replac`` | restore at `domain/type_taxonomy.rs:275` |
| 399 | ``///`` | restates |
| 400 | ``/// # Arguments`` | restates |
| 401 | ``///`` | restates |
| 402 | ``/// * `issues` - The validation issues to fix`` | restates |
| 403 | ``///`` | restates |
| 404 | ``/// # Returns`` | restates |
| 405 | ``///`` | restates |
| 406 | ``/// A vector of fixes to apply (empty if no fixable issues)`` | restates |
| 420 | ``// No suggestion available`` | restates |
| 511 | ``// swap is 2 operations`` | restates |
| 526 | ``// Single character typos`` | restates |
| 539 | ``// Too different - no reasonable match`` | restates |
| 551 | ``// Even exact matches should be found`` | restates |
| 561 | ``// typo`` | restates |
| 667 | ``// No fix generated without suggestion`` | restates |

## Edits:

Static comparison verified the code and attributes against both the input file and `c99fc88ee`. The steward’s overview is byte-identical to the input. The audited file contained no protected derives or evidence citations. `git diff --check` passed. Build and test verification is with the lead.

```text
deleted L29
deleted L32
deleted L38
deleted L45
deleted L55
restored /// Map of type name to its level (1 = highest, higher numbers = lower) at L53
deleted L60
deleted L65
deleted L66
deleted L67
deleted L68
deleted L69
deleted L70
deleted L125
restored /// Returns an iterator over all (type_name, namespace) pairs for membership labels. at L114
deleted L159
deleted L160
deleted L162
deleted L218
deleted L219
deleted L220
deleted L221
deleted L222
deleted L223
deleted L224
deleted L225
deleted L226
deleted L227
deleted L228
deleted L229
deleted L236
deleted L239
deleted L242
deleted L244
deleted L263
deleted L264
deleted L265
deleted L266
deleted L267
deleted L268
deleted L269
deleted L270
deleted L271
deleted L272
deleted L273
deleted L274
deleted L281
deleted L284
deleted L287
deleted L293
deleted L296
deleted L299
restored /// Currently only generates fixes for unknown type labels with suggested replacements. at L275
deleted L421
kept: 14, deleted: 51, restored: 3
```

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 343 | Leaf-level issues (like tasks) should belong to higher-level organizational units (epics, milestones) for better tracking and strategic visibility. | The reason for requiring parent associations on leaf issues is no longer stated; the working tree describes the check but not its tracking and visibility rationale. | `validate_orphans` |

LOST: 1

## Verbatim restorations applied

restored at L238
restored: 1

## Lead adjudication

- Lines 1–3 are the REQ-06 correction (the lead's wording, recorded under check (d)).
