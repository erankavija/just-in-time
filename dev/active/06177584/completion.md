# Completion: Dependency tree repeats shared subtrees at every path (06177584)

## Change

`DependencyGraph::expand` unfolds each reachable issue at one occurrence: the
first one breadth-first, which is on a shortest path from the root. Every other
occurrence is a childless reference. `DependencyTreeNode` carries `reference`,
and human output marks a reference `(shared, reference)`.

## Evidence

| Criterion | Evidence |
|---|---|
| REQ-01 | `test_expand_unfolds_each_node_once_at_its_distance_over_arbitrary_dags` (`crates/jit/src/graph/mod.rs`) |
| REQ-02 | The same property test asserts occurrences $\le V + E$ within the depth bound over generated DAGs and depths |
| REQ-03 | `test_graph_deps_diamond_unfolds_shared_issue_once_in_json_and_human_output` (`crates/jit/tests/cli_query_graph/graph_depth_tests.rs`) |
| REQ-04 | See measurement below |

Measurement on 2026-11-11, this repository, `graph deps df129d9e --depth 0 --json`.
"Before" is the installed release build at main `b26f4d9f7`; "after" is the
debug build of this change:

| | Bytes | Wall time |
|---|---|---|
| Before | 750,343,813 | 2.6 s |
| After | 424,995 | 0.08 s |

The tree now holds 670 occurrences: 379 full (one per distinct dependency,
equal to `summary.total`) and 291 references.
