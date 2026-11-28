# crates/jit/src/graph/mod.rs — round 6 listing (cd65f98a)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Line numbers refer to the assigned version of `crates/jit/src/graph/mod.rs`. Homes refer to the final version, with paths relative to `crates/jit/src/`. I checked every derive and found zero protected rustdoc lines and zero evidence citations in the start version. `git diff --check` passed, and every non-comment byte matches the assigned version.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | ``//! Dependency graph operations and validation.`` | keep | orientation | graph/mod.rs:1 |
| 2 | ``//!`` | delete | Empty separator | restates |
| 15 | ``/// Which way a traversal follows dependency edges.`` | delete | Enum summary | restates |
| 18 | ``/// Outgoing edges: the nodes a node depends on.`` | keep | contract | graph/mod.rs:16 |
| 20 | ``/// Incoming edges: the nodes that depend on a node.`` | keep | contract | graph/mod.rs:18 |
| 24 | ``/// One node of a depth-bounded unfolding of the graph ([`DependencyGraph::expan`` | keep | contract | graph/mod.rs:22 |
| 25 | ``///`` | keep | invariant, paragraph separator | graph/mod.rs:23 |
| 26 | ``/// Each reachable node is unfolded at one occurrence, on a shortest path from`` | keep | invariant | graph/mod.rs:24 |
| 27 | ``/// the expansion root; its other occurrences are references without children,`` | keep | invariant | graph/mod.rs:25 |
| 28 | ``/// so the tree has at most one occurrence per node plus one per edge.`` | keep | invariant | graph/mod.rs:26 |
| 32 | ``/// Distance from the expansion root, counting from 1.`` | keep | contract | graph/mod.rs:30 |
| 34 | ``/// Whether this occurrence refers to the node's unfolded occurrence elsewhere.`` | delete | Repeats the occurrence invariant | graph/mod.rs:25 |
| 36 | ``/// Occurrences of this node's own neighbours, empty for a reference and at`` | keep | contract | graph/mod.rs:33 |
| 37 | ``/// the depth bound.`` | keep | contract | graph/mod.rs:34 |
| 42 | ``/// Identity preserved across graph queries.`` | keep | invariant | graph/mod.rs:39 |
| 52 | ``/// The dependency graph has a cycle. `path` is closed: consecutive ids`` | delete | Repeats the variant and detector path format | graph/cycle.rs:22 |
| 53 | ``/// are edges and the first id repeats as the last.`` | delete | Repeats the detector path format | graph/cycle.rs:22 |
| 56 | ``/// Identity of a reference to an absent node.`` | delete | Repeats the variant and error message | restates |
| 68 | ``/// A breadth-first visit order and the first predecessor of each non-seed node.`` | keep | contract | graph/mod.rs:62 |
| 75 | ``/// Visit admitted nodes once, in breadth-first order, with seeds at distance 0.`` | keep | contract | graph/mod.rs:69 |
| 76 | ``/// Rejected nodes are neither reached nor expanded. A bound of 0 is unlimited;`` | keep | contract | graph/mod.rs:70 |
| 77 | ``/// neighbours at the bound are not loaded. The first neighbour error ends the w`` | keep | contract | graph/mod.rs:71 |
| 115 | ``/// Redundancy attributable to one requested edge in a batch with a common sourc`` | keep | contract | graph/mod.rs:109 |
| 118 | ``/// A path from the source to the requested target through edges the`` | keep | contract | graph/mod.rs:112 |
| 119 | ``/// published graph keeps; `None` when the edge is not implied.`` | keep | contract | graph/mod.rs:113 |
| 121 | ``/// Existing direct edges bypassed through this target; empty for an`` | keep | contract | graph/mod.rs:115 |
| 122 | ``/// implied target, which writes nothing.`` | keep | contract | graph/mod.rs:116 |
| 126 | ``/// The effect of a cycle-valid edge, or the error for that edge.`` | keep | contract | graph/mod.rs:120 |
| 129 | ``/// The nodes reached by more than one edge from a node with direct`` | keep | invariant | graph/mod.rs:123 |
| 130 | ``/// dependencies `direct`, each walk seed mapped to the direct dependency it`` | keep | invariant | graph/mod.rs:124 |
| 131 | ``/// leaves from.`` | keep | invariant | graph/mod.rs:125 |
| 166 | ``/// The walk's path from `source` to `target`, when the walk reached it.`` | delete | Repeats the optional path signature | restates |
| 181 | ``/// A path longer than one edge from `source` to `target`: the witness that the`` | keep | contract | graph/mod.rs:174 |
| 182 | ``/// graph implies the edge `source -> target`.`` | keep | contract | graph/mod.rs:175 |
| 195 | ``/// Effects in request order, over present adjacency in both directions.`` | keep | contract | graph/mod.rs:188 |
| 196 | ``/// Targets must be distinct new edges with present endpoints.`` | keep | contract | graph/mod.rs:189 |
| 211 | ``// A target is implied when a path longer than one edge reaches it in the`` | keep | contract | graph/mod.rs:204 |
| 212 | ``// candidate graph, which holds every requested edge.`` | keep | contract | graph/mod.rs:205 |
| 224 | ``// Index the existing edges that a path through the source could bypass.`` | keep | rationale | graph/mod.rs:217 |
| 260 | ``// Every implied target stays reachable through the source's surviving and`` | keep | invariant | graph/mod.rs:253 |
| 261 | ``// added direct dependencies, so its path is drawn from those alone.`` | keep | invariant | graph/mod.rs:254 |
| 295 | ``/// A successful cycle check enumerates the requested target's entire closure.`` | keep | contract | graph/mod.rs:288 |
| 314 | ``/// Provides DAG enforcement and graph operations for any type implementing `Gra`` | delete | Repeats the type bound and module purpose | restates |
| 315 | ``/// All methods are pure functions that do not modify the graph structure.`` | keep | invariant | graph/mod.rs:307 |
| 318 | ``/// Reverse edges, distinct and in dependent id order.`` | keep | invariant | graph/mod.rs:310 |
| 320 | ``/// Node ids in the order given to [`new`](Self::new), the detector's seed`` | keep | invariant | graph/mod.rs:312 |
| 321 | ``/// order.`` | keep | invariant | graph/mod.rs:313 |
| 326 | ``/// Create a new dependency graph from a list of nodes, building its`` | keep | contract | graph/mod.rs:318 |
| 327 | ``/// reverse index in linear time for id-ordered input.`` | keep | contract | graph/mod.rs:319 |
| 334 | ``// Capture order is id order, so its reverse lists already have their`` | keep | rationale | graph/mod.rs:326 |
| 335 | ``// traversal order. A repeated id takes its last record.`` | keep | rationale and contract | graph/mod.rs:327 |
| 359 | ``/// The ids `id` reaches by one edge in `direction`: dependency-declaration`` | keep | contract | graph/mod.rs:351 |
| 360 | ``/// order for [`Direction::Dependencies`], id order for`` | keep | contract | graph/mod.rs:352 |
| 361 | ``/// [`Direction::Dependents`].`` | keep | contract | graph/mod.rs:353 |
| 381 | ``/// Walk in breadth-first order, excluding `start` and absent nodes.`` | keep | contract | graph/mod.rs:373 |
| 382 | ``/// `max_depth` bounds shortest-path distance: 1 yields immediate neighbours,`` | delete | Repeats the breadth-first distance convention | graph/mod.rs:69 |
| 383 | ``/// and 0 is unlimited.`` | delete | Repeats the walk's zero-bound convention | graph/mod.rs:70 |
| 411 | ``/// Unfold the graph from `start` in `direction` into a tree, stopping at`` | delete | Repeats the expansion shape | graph/mod.rs:22 |
| 412 | ``/// `max_depth`.`` | delete | Repeats the expansion depth rule | graph/mod.rs:404 |
| 413 | ``///`` | delete | Empty separator | restates |
| 414 | ``/// Returns the occurrences of `start`'s neighbours; `start` itself is not in`` | keep | contract | graph/mod.rs:401 |
| 415 | ``/// the result. A node reached by several paths occurs once per incoming`` | keep | contract | graph/mod.rs:402 |
| 416 | ``/// edge, unfolded only under its breadth-first parent (ties follow`` | keep | contract | graph/mod.rs:403 |
| 417 | ``/// neighbour order) and a reference elsewhere. `max_depth` counts edges`` | keep | contract | graph/mod.rs:404 |
| 418 | ``/// from `start`, 0 being unlimited.`` | keep | contract | graph/mod.rs:405 |
| 429 | ``/// Each node within `max_depth` of `start`, mapped to the neighbour it is`` | delete | Repeats the predecessor map and walk bound | graph/mod.rs:62 |
| 430 | ``/// first reached from breadth-first, which puts it on a shortest path.`` | delete | Repeats the first-predecessor rule | graph/mod.rs:62 |
| 443 | ``/// Unfold the neighbours of `id` at `level`, descending only along`` | delete | Repeats the expansion's starting point and parent rule | graph/mod.rs:401 |
| 444 | ``/// `parents` edges until `max_depth`.`` | delete | Repeats the parent and depth rules | graph/mod.rs:403 |
| 505 | ``/// Check that the edge `from_id → to_id` would close no cycle.`` | delete | Repeats the scoped cycle check | graph/mod.rs:488 |
| 506 | ``///`` | delete | Empty separator | restates |
| 507 | ``/// Searches only what `to_id` reaches once the edge is in place, and`` | keep | contract | graph/mod.rs:488 |
| 508 | ``/// reports the cycle through the new edge when the graph is acyclic`` | keep | contract | graph/mod.rs:489 |
| 509 | ``/// without it.`` | keep | contract | graph/mod.rs:490 |
| 526 | ``/// The dependencies of `id` that are nodes of the graph, in declaration`` | delete | Repeats the method name and dependency order | graph/mod.rs:351 |
| 527 | ``/// order.`` | delete | Repeats dependency order | graph/mod.rs:351 |
| 536 | ``/// Every node after all of its dependencies, seeded in the order the nodes`` | delete | Repeats detector ordering | graph/cycle.rs:14 |
| 537 | ``/// were given to [`new`](Self::new), so the order and a reported cycle are`` | delete | Repeats the stored seed-order invariant | graph/mod.rs:312 |
| 538 | ``/// a function of the input.`` | delete | Repeats detector determinism | graph/cycle.rs:18 |
| 546 | ``/// Each node's rank, the length of its longest dependency path to a sink:`` | keep | contract | graph/mod.rs:522 |
| 547 | ``/// 0 without dependencies in the graph, otherwise one more than its`` | keep | contract | graph/mod.rs:523 |
| 548 | ``/// highest-ranked dependency. A cyclic graph has no ranks and yields`` | keep | contract | graph/mod.rs:524 |
| 549 | ``/// [`GraphError::CycleDetected`].`` | keep | contract | graph/mod.rs:525 |
| 564 | ``/// Get all root nodes (nodes with no dependencies)`` | keep | contract | graph/mod.rs:540 |
| 573 | ``/// Every node that directly depends on `node_id`, sorted by id.`` | delete | Repeats the reverse-edge order | graph/mod.rs:310 |
| 578 | ``/// Every node that transitively depends on `node_id`.`` | delete | Repeats the method name | restates |
| 583 | ``/// Every dependency reachable from `node_id`, excluding the node itself.`` | delete | Repeats the method name and traversal's start exclusion | graph/mod.rs:373 |
| 588 | ``/// Every node with neither dependencies nor dependents, in O(V + E).`` | keep | contract | graph/mod.rs:561 |
| 599 | ``/// Validate that the graph is a DAG; the only error is [`GraphError::CycleDetec`` | keep | contract | graph/mod.rs:572 |
| 604 | ``/// Direct dependencies reachable by a path of at least two edges.`` | delete | Repeats the implication criterion | graph/mod.rs:174 |
| 615 | ``// Rank strictly decreases along each edge. At the lowest target rank`` | keep | rationale | graph/mod.rs:587 |
| 616 | ``// only a direct dependency can still contribute to the reduction.`` | keep | rationale | graph/mod.rs:588 |
| 635 | ``/// Minimal in-graph dependencies in declaration order, using this graph's`` | keep | contract | graph/mod.rs:607 |
| 636 | ``/// [dependency ranks](Self::dependency_ranks).`` | keep | contract | graph/mod.rs:608 |
| 649 | ``/// Find shortest path between two nodes (excluding direct edge).`` | delete | Repeats the direct-edge exclusion | graph/mod.rs:621 |
| 650 | ``///`` | delete | Empty separator | restates |
| 651 | ``/// Returns the shortest path that doesn't use the direct edge from `from` to `t`` | keep | contract | graph/mod.rs:621 |
| 652 | ``/// Useful for reporting alternative paths when detecting redundant dependencies`` | delete | Repeats the path's role as an implication witness | graph/mod.rs:174 |
| 653 | ``///`` | delete | Empty separator | restates |
| 654 | ``/// Returns nodes along the path, or an empty vector if no path exists.`` | keep | contract | graph/mod.rs:622 |
| 655 | ``/// References to absent nodes are skipped.`` | keep | contract | graph/mod.rs:623 |
| 685 | ``/// Redundant edges in input node and dependency order, or the detector's cycle.`` | keep | contract | graph/mod.rs:653 |
| 703 | ``/// The error for a closed path of borrowed ids.`` | delete | Repeats the signature and detector path format | graph/cycle.rs:22 |
| 711 | ``/// How many occurrences each node id has across `forest`.`` | delete | Repeats the count function and its types | restates |
| 712 | ``///`` | delete | Empty separator | restates |
| 713 | ``/// A count above 1 marks a node shared between paths, the diamonds a`` | delete | Repeats the multiple-occurrence rule | graph/mod.rs:402 |
| 714 | ``/// dependency tree flags.`` | delete | Continues the repeated multiple-occurrence explanation | graph/mod.rs:402 |
| 725 | ``/// Rebuild this occurrence bottom-up in the caller's shape.`` | delete | Repeats the already-built children contract | graph/mod.rs:688 |
| 726 | ``///`` | delete | Empty separator | restates |
| 727 | ``/// `build` receives the occurrence and its already-built children. It lets`` | keep first sentence | contract | graph/mod.rs:688 |
| 728 | ``/// a command project an expansion into a view type without walking the`` | delete | Repeats what the generic fold callback does | restates |
| 729 | ``/// tree itself.`` | delete | Continues the fold usage paraphrase | restates |
| 894 | ``/// A → B → C → D chain plus a shortcut A → C, exercising depth bounds and`` | delete | Narrates the fixture and its named tests | restates |
| 895 | ``/// the shared node C.`` | delete | Narrates the fixture edges | restates |
| 938 | ``// C is unfolded at its shortest occurrence, directly under A; under B`` | delete | Previews the assertions | restates |
| 939 | ``// it is a reference, so D occurs once.`` | delete | Previews the assertions | restates |
| 984 | ``/// Random DAG: node `i` may only depend on nodes `< i`, so `edges[i]` is the`` | keep | invariant | graph/mod.rs:939 |
| 985 | ``/// mask of admissible predecessors, keeping the graph acyclic by construction.`` | keep | invariant | graph/mod.rs:940 |
| 1015 | ``// Reference distances by relaxation, independent of visit order.`` | keep | rationale | graph/mod.rs:970 |
| 1133 | ``// Two targets share a sink, one reaches a third target, and a`` | delete | Narrates generated fixture edges | restates |
| 1134 | ``// grandparent of the source also points to shared and private sinks.`` | delete | Narrates generated fixture edges | restates |
| 1261 | ``/// Counterexamples, as `(masks, source, requested)` over reduced graphs.`` | keep | contract | graph/mod.rs:1214 |
| 1262 | ``/// To ignoring the source's descendants: `u -> a -> b -> v` beside`` | keep | rationale | graph/mod.rs:1215 |
| 1263 | ``/// `p -> c -> d -> q` makes `u -> v` redundant; `u -> a -> d -> q` beside`` | keep | rationale | graph/mod.rs:1216 |
| 1264 | ``/// `p -> c -> b -> v` leaves it valid. To drawing a path through a skipped`` | keep | rationale | graph/mod.rs:1217 |
| 1265 | ``/// request: given `b -> c -> d`, the batch `s -> d, c, b` writes only`` | keep | rationale | graph/mod.rs:1218 |
| 1266 | ``/// `s -> b`, so both implying paths run through it.`` | keep | rationale | graph/mod.rs:1219 |
| 1297 | ``// A chain with random chords, two equal-rank branches at its head,`` | delete | Narrates generated fixture edges | restates |
| 1298 | ``// and a common parent with a shortcut into the lower half.`` | delete | Narrates generated fixture edges | restates |

## Part B

The final diff against `c99fc88ee` has 78 removed comment rows, including the original form of the line that retained its first sentence.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 2 | ``//!`` | restates |
| 3 | ``//! Provides DAG enforcement, cycle detection, and graph traversal operations.`` | home graph/mod.rs:1 |
| 4 | ``//!`` | restates |
| 5 | ``//! The graph module provides a generic `DependencyGraph<T>` that works with any`` | restates |
| 6 | ``//! type implementing the `GraphNode` trait. This allows the same DAG algorithms`` | restates |
| 7 | ``//! to be used for issues, tasks, packages, or any other dependency relationship`` | restates |
| 20 | ``/// Which way a traversal follows dependency edges.`` | restates |
| 36 | ``/// The node this occurrence stands for.`` | restates |
| 40 | ``/// Whether this occurrence refers to the node's unfolded occurrence elsewhere.`` | home graph/mod.rs:25 |
| 47 | ``/// Trait for types that can participate in a dependency graph`` | restates |
| 48 | ``///`` | restates |
| 49 | ``/// Types implementing this trait can be used with `DependencyGraph` to enforce`` | restates |
| 50 | ``/// DAG properties, detect cycles, and perform graph traversals.`` | home graph/mod.rs:1 |
| 55 | ``/// Unique identifier for this node`` | restates |
| 58 | ``/// IDs of nodes this node depends on`` | restates |
| 62 | ``/// Errors that can occur during graph operations`` | restates |
| 65 | ``/// The dependency graph has a cycle. `path` is closed: consecutive ids`` | home graph/cycle.rs:22 |
| 66 | ``/// are edges and the first id repeats as the last.`` | home graph/cycle.rs:22 |
| 69 | ``/// Identity of a reference to an absent node.`` | restates |
| 179 | ``/// The walk's path from `source` to `target`, when the walk reached it.`` | restates |
| 327 | ``/// Generic dependency graph with cycle detection and traversal`` | restates |
| 328 | ``///`` | restates |
| 329 | ``/// Provides DAG enforcement and graph operations for any type implementing `Gra`` | restates |
| 388 | ``/// The direct dependents of `id`, read from the reverse index.`` | restates |
| 398 | ``/// `max_depth` bounds shortest-path distance: 1 yields immediate neighbours,`` | home graph/mod.rs:69 |
| 399 | ``/// and 0 is unlimited.`` | home graph/mod.rs:70 |
| 427 | ``/// Unfold the graph from `start` in `direction` into a tree, stopping at`` | home graph/mod.rs:22 |
| 428 | ``/// `max_depth`.`` | home graph/mod.rs:404 |
| 429 | ``///`` | restates |
| 445 | ``/// Each node within `max_depth` of `start`, mapped to the neighbour it is`` | home graph/mod.rs:62 |
| 446 | ``/// first reached from breadth-first, which puts it on a shortest path.`` | home graph/mod.rs:62 |
| 459 | ``/// Unfold the neighbours of `id` at `level`, descending only along`` | home graph/mod.rs:401 |
| 460 | ``/// `parents` edges until `max_depth`.`` | home graph/mod.rs:403 |
| 521 | ``/// Check that the edge `from_id → to_id` would close no cycle.`` | home graph/mod.rs:488 |
| 522 | ``///`` | restates |
| 542 | ``/// The dependencies of `id` that are nodes of the graph, in declaration`` | home graph/mod.rs:351 |
| 543 | ``/// order.`` | home graph/mod.rs:351 |
| 552 | ``/// Every node after all of its dependencies, seeded in the order the nodes`` | home graph/cycle.rs:14 |
| 553 | ``/// were given to [`new`](Self::new), so the order and a reported cycle are`` | home graph/mod.rs:312 |
| 554 | ``/// a function of the input.`` | home graph/cycle.rs:18 |
| 589 | ``/// Every node that directly depends on `node_id`, sorted by id.`` | home graph/mod.rs:310 |
| 594 | ``/// Every node that transitively depends on `node_id`.`` | restates |
| 599 | ``/// Every dependency reachable from `node_id`, excluding the node itself.`` | home graph/mod.rs:373 |
| 620 | ``/// Direct dependencies reachable by a path of at least two edges.`` | home graph/mod.rs:174 |
| 665 | ``/// Find shortest path between two nodes (excluding direct edge).`` | home graph/mod.rs:621 |
| 666 | ``///`` | restates |
| 668 | ``/// Useful for reporting alternative paths when detecting redundant dependencies`` | home graph/mod.rs:174 |
| 669 | ``///`` | restates |
| 719 | ``/// The error for a closed path of borrowed ids.`` | home graph/cycle.rs:22 |
| 727 | ``/// How many occurrences each node id has across `forest`.`` | restates |
| 728 | ``///`` | restates |
| 729 | ``/// A count above 1 marks a node shared between paths, the diamonds a`` | home graph/mod.rs:402 |
| 730 | ``/// dependency tree flags.`` | home graph/mod.rs:402 |
| 741 | ``/// Rebuild this occurrence bottom-up in the caller's shape.`` | home graph/mod.rs:688 |
| 742 | ``///`` | restates |
| 743 | ``/// `build` receives the occurrence and its already-built children. It lets`` | home graph/mod.rs:688 |
| 744 | ``/// a command project an expansion into a view type without walking the`` | restates |
| 745 | ``/// tree itself.`` | restates |
| 775 | ``// Dummy node type for testing generic graph functionality`` | restates |
| 901 | ``// Tests for depth-bounded traversal and expansion`` | restates |
| 913 | ``/// A → B → C → D chain plus a shortcut A → C, exercising depth bounds and`` | restates |
| 914 | ``/// the shared node C.`` | restates |
| 952 | ``// A's neighbours, in declaration order.`` | restates |
| 958 | ``// C is unfolded at its shortest occurrence, directly under A; under B`` | restates |
| 959 | ``// it is a reference, so D occurs once.`` | restates |
| 1024 | ``/// On any DAG and depth bound, every node within the bound is unfolded`` | home graph/mod.rs:24 |
| 1025 | ``/// exactly once, at its shortest distance from the root; every other`` | home graph/mod.rs:24 |
| 1026 | ``/// occurrence is a childless reference; and the tree has at most one`` | home graph/mod.rs:25 |
| 1027 | ``/// occurrence per node plus one per edge within the bound.`` | home graph/mod.rs:26 |
| 1078 | ``/// Every reverse-index query equals its definition over the input edges:`` | restates |
| 1079 | ``/// direct dependents list the node, and`` | restates |
| 1080 | ``/// an isolated node has no edge at either end.`` | restates |
| 1160 | ``// Two targets share a sink, one reaches a third target, and a`` | restates |
| 1161 | ``// grandparent of the source also points to shared and private sinks.`` | restates |
| 1189 | ``/// Checks one request against whole-graph redundancy and shadow attribution.`` | restates |
| 1227 | ``// The published graph: added targets written, every shadowed edge dropped.`` | restates |
| 1326 | ``// A chain with random chords, two equal-rank branches at its head,`` | restates |
| 1327 | ``// and a common parent with a shortcut into the lower half.`` | restates |

**Edits:**

```text
deleted L2
deleted L15
deleted L34
deleted L52
deleted L53
deleted L56
deleted L166
deleted L314
deleted L382
deleted L383
deleted L411
deleted L412
deleted L413
deleted L429
deleted L430
deleted L443
deleted L444
deleted L505
deleted L506
deleted L526
deleted L527
deleted L536
deleted L537
deleted L538
deleted L573
deleted L578
deleted L583
deleted L604
deleted L649
deleted L650
deleted L652
deleted L653
deleted L703
deleted L711
deleted L712
deleted L713
deleted L714
deleted L725
deleted L726
deleted L727 (second sentence only, continuing on L728 and L729)
deleted L728
deleted L729
deleted L894
deleted L895
deleted L938
deleted L939
deleted L1133
deleted L1134
deleted L1297
deleted L1298
kept: 80, deleted: 49, restored: 0
```

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 55 | Unique identifier for this node | Requires each node’s ID to identify it uniquely; the remaining identity comment does not state uniqueness. | `GraphNode::id` |

LOST: 1

## Screen items rejected by the lead

- old 55 ("Unique identifier for this node"): the issue names graph/mod.rs:55 as a Restates-the-code example; stays deleted.
