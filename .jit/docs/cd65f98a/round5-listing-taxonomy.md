# Comment listing: crates/jit/src/domain/type_taxonomy.rs

| line | text (first 80 chars) | decision | category or delete reason |
|------|-----------------------|----------|---------------------------|
| 1 | //! Pure validation of configured issue-type labels and their membership labels; | keep | orientation |
| 2 | //! graph containment is handled by [`crate::graph::hierarchy`]. Dependencies are | keep | orientation |
| 3 | //! restricted by type: any issue may depend on any other. | keep | orientation |
| 51 | /// Configuration for issue type hierarchy. | delete | Restates the type name |
| 52 | /// | delete | Blank separator for deleted prose |
| 53 | /// Defines the hierarchy levels and their associated membership label namespaces. | keep | contract |
| 58 | /// Map of type name to its membership label namespace | keep | contract |
| 59 | /// e.g., "epic" -> "epic" means type:epic uses epic:* labels | delete | Example repeats the field mapping |
| 60 | /// e.g., "release" -> "milestone" means type:release uses milestone:* labels | delete | Example repeats the field mapping |
| 65 | /// A hierarchy with no types and no membership associations, held by a | keep | contract |
| 66 | /// repository whose `config.toml` declares no `[type_hierarchy]`. | keep | contract |
| 67 | /// | keep | contract |
| 68 | /// Every query over it resolves nothing: no type is known, no level is | keep | contract |
| 69 | /// deepest, and no type is strategic, so the validations keyed on the | keep | contract |
| 70 | /// hierarchy report nothing. | keep | contract |
| 78 | /// Builds a hierarchy from the repository's type and membership declarations. | delete | Restates the function and its input |
| 86 | /// Creates a new hierarchy configuration from a map of type names to levels. | delete | Restates the function and signature |
| 87 | /// | delete | Blank separator for deleted prose |
| 88 | /// # Arguments | delete | Parameter docs duplicate the signature |
| 89 | /// | delete | Blank separator for deleted parameter docs |
| 90 | /// * `types` - Map of type names to hierarchy levels | delete | Duplicates the parameter name and type |
| 91 | /// * `label_associations` - Map of type names to membership label namespaces | delete | Duplicates the parameter name and type |
| 92 | /// | delete | Blank separator for deleted prose |
| 93 | /// # Errors | keep | contract |
| 94 | /// | keep | contract |
| 95 | /// Returns `ConfigError` if: | keep | contract |
| 96 | /// - Any type name is empty | keep | contract |
| 97 | /// - Any level is 0 | keep | contract |
| 133 | /// Returns an iterator over all (type_name, namespace) pairs for membership labels. | delete | Restates the method and return type |
| 134 | /// | delete | Blank separator for deleted prose |
| 135 | /// This provides the reverse mapping: for each membership namespace, which types | keep | contract |
| 169 | matrix[i][j + 1] + 1, // deletion | keep | rationale |
| 170 | matrix[i + 1][j] + 1, // insertion | keep | rationale |
| 172 | matrix[i][j] + cost, // substitution | keep | rationale |
| 180 | /// Finds the closest matching type for an unknown type name. | delete | Restates the function name |
| 181 | /// | delete | Blank separator for deleted prose |
| 182 | /// Returns the best match based on Levenshtein distance, or None if no reasonable | keep | contract |
| 183 | /// A match is considered reasonable if the distance is <= 3. | keep | contract |
| 206 | /// Detects all hierarchy validation issues for a given issue. | delete | Restates the function name |
| 207 | /// | delete | Blank separator for deleted prose |
| 208 | /// This function checks: | delete | Boilerplate |
| 209 | /// 1. Whether the issue has a valid type label | delete | Incomplete restatement of the implementation |
| 210 | /// | delete | Blank separator for deleted prose |
| 211 | /// Note: Type hierarchy is orthogonal to the dependency DAG. Dependencies can flow in any | delete | Repeats the module overview |
| 212 | /// direction regardless of type. The hierarchy only validates type labels are known/valid. | delete | Repeats the module overview |
| 213 | /// | delete | Blank separator for deleted prose |
| 214 | /// # Arguments | delete | Parameter docs duplicate the signature |
| 215 | /// | delete | Blank separator for deleted parameter docs |
| 216 | /// * `config` - The hierarchy configuration | delete | Duplicates the parameter name and type |
| 217 | /// * `issue_id` - The ID of the issue to validate | delete | Duplicates the parameter name and type |
| 218 | /// * `labels` - The labels of the issue | delete | Duplicates the parameter name and type |
| 219 | /// | delete | Blank separator for deleted prose |
| 220 | /// # Returns | delete | Return docs duplicate the signature |
| 221 | /// | delete | Blank separator for deleted return docs |
| 222 | /// A vector of validation issues found (empty if no issues) | delete | Duplicates the return type |
| 230 | // An invalid type label format is caught by label validation. | keep | rationale |
| 246 | /// Validates that strategic types have their identifying labels. | delete | Restates the function name |
| 247 | /// | delete | Blank separator for deleted prose |
| 248 | /// Strategic types (epic, milestone) should have matching labels for identification. | delete | Hard-codes a configurable taxonomy |
| 249 | /// For example, an issue with `type:epic` should have an `epic:*` label. | delete | Example conflicts with configurable associations |
| 250 | /// | delete | Blank separator for deleted prose |
| 251 | /// # Arguments | delete | Parameter docs duplicate the signature |
| 252 | /// | delete | Blank separator for deleted parameter docs |
| 253 | /// * `config` - The hierarchy configuration | delete | Duplicates the parameter name and type |
| 254 | /// * `issue` - The issue to validate | delete | Duplicates the parameter name and type |
| 255 | /// | delete | Blank separator for deleted prose |
| 256 | /// # Returns | delete | Return docs duplicate the signature |
| 257 | /// | delete | Blank separator for deleted return docs |
| 258 | /// A vector of warnings if strategic labels are missing | delete | Duplicates the return type |
| 288 | /// Validates that leaf-level issues have parent association labels. | keep | contract |
| 289 | /// | keep | contract |
| 290 | /// Leaf-level issues (like tasks) should belong to higher-level organizational units | keep | rationale |
| 291 | /// (epics, milestones) for better tracking and strategic visibility. | keep | rationale |
| 292 | /// | keep | rationale |
| 293 | /// # Arguments | delete | Parameter docs duplicate the signature |
| 294 | /// | delete | Blank separator for deleted parameter docs |
| 295 | /// * `config` - The hierarchy configuration | delete | Duplicates the parameter name and type |
| 296 | /// * `issue` - The issue to validate | delete | Duplicates the parameter name and type |
| 297 | /// | delete | Blank separator for deleted prose |
| 298 | /// # Returns | delete | Return docs duplicate the signature |
| 299 | /// | delete | Blank separator for deleted return docs |
| 300 | /// A vector of warnings if the issue is an orphaned leaf | delete | Duplicates the return type |
| 317 | // Find the maximum level (lowest in hierarchy) | keep | rationale |
| 320 | return warnings; // Only the greatest configured level is a leaf. | keep | contract |
| 340 | /// Generates fixes for validation issues. | delete | Restates the function name |
| 341 | /// | delete | Blank separator for deleted prose |
| 342 | /// Currently only generates fixes for unknown type labels with suggested replacements. | delete | Narrates current implementation |
| 343 | /// | delete | Blank separator for deleted prose |
| 344 | /// # Arguments | delete | Parameter docs duplicate the signature |
| 345 | /// | delete | Blank separator for deleted parameter docs |
| 346 | /// * `issues` - The validation issues to fix | delete | Duplicates the parameter name and type |
| 347 | /// | delete | Blank separator for deleted prose |
| 348 | /// # Returns | delete | Return docs duplicate the signature |
| 349 | /// | delete | Blank separator for deleted return docs |
| 350 | /// A vector of fixes to apply (empty if no fixable issues) | delete | Duplicates the return type |
| 455 | assert_eq!(levenshtein_distance(&action, "actoin"), 2); // swap is 2 operations | keep | rationale |

kept: 31, deleted: 65, not-a-comment: 0