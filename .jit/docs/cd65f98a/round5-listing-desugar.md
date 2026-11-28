# Comment listing: crates/jit/src/validation/desugar.rs

| line | text (first 80 chars) | decision | category or delete reason |
|------|-----------------------|----------|---------------------------|
| 1 | `//! Desugar shorthand rule kinds into equivalent JSON Schema (Draft 2020-12).` | keep | orientation |
| 9 | `/// Lower a shorthand [`Assertion`] to its equivalent JSON Schema (Draft 2020-12).` | keep | contract |
| 10 | `///` | keep | contract |
| 11 | `/// Returns \`Some(schema)\` for the four local shorthand kinds and \`None\` for the` | keep | contract |
| 12 | `/// raw [`Assertion::JsonSchema`], the [`Assertion::CheckerCommand`] escape hatch,` | keep | contract |
| 13 | `/// and the graph kinds (which carry no schema). The returned schema validates` | keep | contract |
| 14 | `/// against the canonical [`Projection`](crate::domain::projection::Projection)` | keep | contract |
| 15 | `/// safe to feed directly to the` | keep | contract |
| 16 | `/// [`SchemaEngine`](crate::validation::engine::SchemaEngine).` | keep | contract |
| 17 | `///` | keep | contract |
| 18 | `/// This function is pure: no I/O, deterministic in its input.` | keep | contract |
| 42 | `/// Desugar a \`require-label\` shorthand into a cardinality constraint on the` | keep | contract |
| 43 | `/// \`labels.<ns>\` array of the projection.` | keep | contract |
| 44 | `///` | keep | contract |
| 45 | `/// Two label forms are handled per the rules model:` | keep | contract |
| 46 | `///` | keep | contract |
| 47 | `/// - **Wildcard \`ns:*\`** — constrains the *size* of the namespace's array via` | keep | contract |
| 48 | `///   \`minItems\`/\`maxItems\`. Since the kind is "require", an absent \`min\`` | keep | contract |
| 49 | `///   defaults to \`1\` (at least one label in the namespace), which is expressed` | keep | contract |
| 50 | `///   by making \`<ns>\` a \`required\` property of \`labels\`.` | keep | contract |
| 51 | `/// - **Exact \`ns:value\`** — constrains how many array entries equal \`value\` via` | keep | contract |
| 52 | `///   \`contains\` (with \`const: value\`) plus \`minContains\`/\`maxContains\`. An` | keep | contract |
| 53 | `///   absent \`min\` again defaults to \`1\` (the value must appear at least once).` | keep | contract |
| 54 | `///` | keep | contract |
| 55 | `/// A label with no \`:\` is treated as a bare namespace with no value (wildcard` | keep | contract |
| 56 | `/// semantics on the whole namespace).` | keep | contract |
| 70 | `// Build the array sub-schema directly as a JSON object so no fallible` | keep | rationale |
| 71 | `// downcast (and therefore no panic path) is needed in library code.` | keep | rationale |
| 91 | `// \`min >= 1\` means the namespace must exist at all, so require it on \`labels\`.` | keep | rationale |
| 99 | `// Build the array sub-schema directly as a JSON object so no fallible` | delete | repeats rationale kept at lines 70–71 |
| 100 | `// downcast (and therefore no panic path) is needed in library code.` | delete | repeats rationale kept at lines 70–71 |
| 104 | `// \`minContains: 0\` would make \`contains\` vacuously satisfied, so only a` | keep | rationale |
| 105 | `// positive minimum actually constrains presence.` | keep | rationale |
| 125 | `// The value must appear at least once unless \`min\` was explicitly 0, which` | delete | inaccurate: the code does not require the namespace when `min` is 0 |
| 126 | `// requires the namespace array to exist.` | delete | inaccurate: the code does not require the namespace when `min` is 0 |
| 133 | `/// Desugar a \`label-value-pattern\` shorthand into a \`pattern\` constraint on the` | keep | contract |
| 134 | `/// items of \`labels.<namespace>\`.` | keep | contract |
| 135 | `///` | keep | contract |
| 136 | `/// Every value in the namespace's array must match \`regex\`. The constraint is` | keep | contract |
| 137 | `/// applied to the array's \`items\`, so the schema does not require the namespace` | keep | contract |
| 138 | `/// to be present — it only constrains the values that ARE present (an absent` | keep | contract |
| 139 | `/// namespace vacuously satisfies the rule, matching "value format" semantics).` | keep | contract |
| 157 | `/// Desugar a \`require-section\` shorthand into a schema asserting that` | keep | contract |
| 158 | `/// \`sections.<slug>\` exists and is non-empty.` | keep | contract |
| 159 | `///` | keep | contract |
| 160 | `/// The heading is normalized to its slug with` | keep | contract |
| 161 | `/// [`slugify_heading`] so it matches the slug` | keep | contract |
| 162 | `/// key the [`Projection`](crate::domain::projection::Projection) uses for the section. The` | keep | contract |
| 163 | `/// section is required to exist and to carry at least one \`items\` entry` | keep | contract |
| 164 | `/// (\`minItems: 1\`), which is what "the section is present" means for a parsed` | keep | contract |
| 165 | `/// body.` | keep | contract |
| 178 | `// Carry the original heading so the message renderer can` | keep | rationale |
| 179 | `// name the section in a finding without a lossy` | keep | rationale |
| 180 | `// de-slugify (CC-4 point 1). It is an annotation keyword:` | keep | rationale |
| 181 | `// jsonschema treats it as a no-op during validation.` | keep | rationale |
| 194 | `/// Desugar a \`require-doc-type\` shorthand into a schema asserting that` | keep | contract |
| 195 | `/// \`doc_types\` contains the value.` | keep | contract |
| 196 | `///` | delete | orphaned paragraph separator after deleting the repeated explanation |
| 197 | `/// \`doc_types\` is an array of distinct document-type strings on the projection;` | delete | repeats the adjacent schema’s `contains` behavior |
| 198 | `/// requiring a value means the array must \`contain\` that constant.` | delete | repeats the adjacent schema’s `contains` behavior |
| 224 | `/// Wrap a JSON Schema value in a \`Rule\` carrying it as a \`json-schema\`` | keep | rationale |
| 225 | `/// assertion, so it can be driven through the real [`SchemaEngine`].` | keep | rationale |
| 284 | `// missing ns -> reject` | keep | contract |
| 285 | `// empty -> reject` | keep | contract |
| 286 | `// 1 -> accept` | keep | contract |
| 287 | `// 2 -> accept` | keep | contract |
| 288 | `// 3 -> reject (> max)` | keep | contract |
| 289 | `// other ns -> reject` | keep | contract |
| 391 | `// Audit (jit:7a2bbe4f) REQ-01: \`desugar_require_label\`'s` | keep | evidence |
| 392 | `// \`label.split_once(':')\` stops at the first colon, so a` | keep | evidence |
| 393 | `// widened-grammar \`@\`-prefixed value (itself carrying \`/\`-delimited` | keep | evidence |
| 394 | `// segments) becomes the schema's \`const\` whole, unsplit any further.` | keep | evidence |
| 448 | `// absent ns -> accept (vacuous)` | delete | repeats the absent-namespace contract at lines 136–139 |
| 449 | `// empty -> accept` | keep | contract |
| 450 | `// matches -> accept` | keep | contract |
| 451 | `// all match -> accept` | keep | contract |
| 452 | `// no match -> reject` | keep | contract |
| 453 | `// one bad -> reject` | keep | contract |
| 486 | `// no sections -> reject` | keep | contract |
| 487 | `// section absent -> reject` | keep | contract |
| 488 | `// empty -> reject` | keep | contract |
| 489 | `// present -> accept` | keep | contract |
| 490 | `// wrong section -> reject` | keep | contract |
| 545 | `// no doc_types -> reject` | keep | contract |
| 546 | `// empty -> reject` | keep | contract |
| 547 | `// present -> accept` | keep | contract |
| 548 | `// present among others -> accept` | keep | contract |
| 549 | `// absent -> reject` | keep | contract |

kept: 80, deleted: 8, not-a-comment: 0