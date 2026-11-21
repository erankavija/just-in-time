# Completion notes: reduction claims sweep (jit:ec393a25)

## Search

Run on `main` at `f404f41d8`, before the change, over the living documents (`docs/`, the root
`README.md`, `dev/*.md`; git pathspec, so `dev/` subdirectories are included):

```sh
git grep -n -i -E -e '<pattern>' -- docs README.md 'dev/*.md'
```

with `<pattern>` the alternation of `transitive(ly)?[- ]reduc`, `always kept`, `kept .*reduced`,
`keeps? the .*graph`, `minimal (set|edges)`, `redundant edge`, `--reduce`, `reduce on add`,
`reduc(e|es|ed|tion) (on|at) add`, `always reduced`, `reduced form`, `stays reduced`,
`remains reduced`, `is dropped`, `are dropped`, `drops the`, `minimal relationships` and
`minimal set`. 55 matching lines, each read in context. Line numbers are those on `main`.

Behaviour judged against: dependency addition rejects, or under `--reduce` repairs, only the
redundancy its requested edges cause (`crates/jit/src/commands/dependency.rs:539-568`); template
application adds each edge under the same rule with the reduce policy
(`crates/jit/src/commands/template.rs:1144-1149`); redundancy a call did not cause stays until
`jit validate --fix` (`crates/jit/tests/fast_issue/dep_add_atomic_tests.rs`,
`test_dependency_add_leaves_unrelated_redundancy_for_validate`).

## Matches

| Location | Sentence | Verdict | Reason |
|---|---|---|---|
| `README.md:22` | - 🔗 **Dependency DAG**: Cycle detection, transitive reduction, atomic edge operations, and DAG-authoritativ… | correct | names transitive reduction as a capability; no claim about the graph's state |
| `README.md:78` | Ordering between siblings is also a dependency edge: `jit dep add $TASK2 $TASK1 --reduce`. Edge operations … | correct | says edge operations reject or repair the redundancy they cause (fixed by fe660f27) |
| `README.md:133` | Cycles are rejected up front, redundant edges are refused (or reduced with `--reduce`), and `jit query dive… | correct | a redundant requested edge is refused, or handled under `--reduce`; no whole-graph claim |
| `dev/TESTING.md:71` | \| `crates/jit/src/graph/mod.rs` (`reduction_tests`) \| Transitive reduction preserves reachability and equ… | correct | names the reduction function's property test |
| `dev/TESTING.md:74` | \| `crates/jit/src/graph/hierarchy.rs` \| Resolution invariants hold on arbitrary DAGs; resolution ignores … | correct | hierarchy resolution property; says nothing about the stored graph |
| `dev/TESTING.md:76` | \| `crates/jit/tests/fast_docs_templates/template_apply_tests.rs` \| Template application yields a transiti… | correct | the template-apply property test asserts its result is reduced; template edges use the `--reduce` policy |
| `dev/benchmarks/cost-slope/README.md:102` | \| G10 shape \| complete-bipartite, width √N, 20 → 200 issues (widths 4 and 14) \| The same validation cost… | correct | cost statement about the reduction's seeding term |
| `dev/benchmarks/graph-engine-39831798/README.md:67` | (`tools/measure.sh`, "Reproducing"). K = 0 drops the hub and deletes the layer-0 issue `k0`, which | correct | unrelated use of the matched words |
| `dev/unowned/archive/studies/file-classification-analysis.md:81` | 14. `transitive-reduction-validation-plan.md` ✓ | correct | archived file inventory naming a plan file |
| `dev/unowned/archive/studies/getting-started-complete.md:766` | # Try transitive reduction (minimal edge set) | correct | archived study naming a reduction option; no claim that the graph stays reduced |
| `dev/unowned/archive/studies/getting-started-complete.md:767` | jit graph show --reduce | correct | same archived example; no claim about the graph's state |
| `dev/unowned/studies/jit-vs-agentic-trends-2026.md:36` | - **DAG enforcement as a first-class tracker primitive.** Transitive reduction + cycle detection in `comman… | correct | the redundancy check does run in `commands/dependency.rs` before each write; no whole-graph claim |
| `dev/vision/9db27a3a-charter.md:195` | exists, so a repository holding applied-profile records drops them with no | correct | unrelated use of the matched words |
| `docs/concepts/core-model.md:457` | - Transitive reduction (minimal edges preferred) | corrected | "minimal edges preferred" left the rule unstated; now states what addition and validate do, citing the guarantees page |
| `docs/concepts/core-model.md:521` | <!-- DAG model, blocking, transitive reduction --> | correct | section-marker comment |
| `docs/concepts/guarantees.md:52` | **Transitive reduction:** | correct | section label |
| `docs/concepts/guarantees.md:54` | Dependency addition rejects, or under `jit dep add --reduce` repairs, only the redundancy the | correct | the guarantee as corrected by fe660f27 |
| `docs/concepts/guarantees.md:56` | default and skipped under `--reduce`. When `A→B` and `A→C` hold, a request for `B→C` shadows | correct | implied request rejected by default, skipped under `--reduce` |
| `docs/concepts/guarantees.md:57` | `A→C`: it is rejected by default, and under `--reduce` JIT adds `B→C` and drops `A→C` in the same | correct | shadowing request added under `--reduce` and the shadowed edge dropped |
| `docs/concepts/planning-bracket.md:92` | reduction drops the redundant `C → B` anchor, yielding `C → impl → B → P`: | corrected | "transitive reduction drops the redundant `C → B` anchor" now names the `jit dep add --reduce` that drops it |
| `docs/concepts/planning-bracket.md:123` | The DAG is always kept in **transitively-reduced** form (an invariant JIT already | corrected | "The DAG is always kept in transitively-reduced form" replaced by the guarantee as the guarantees page states it, with a citation |
| `docs/concepts/planning-bracket.md:124` | maintains: dependencies reduce on add, and `jit validate` enforces/`--fix`es it). | corrected | "dependencies reduce on add" removed with the sentence above |
| `docs/concepts/planning-bracket.md:246` | This exclusion drops the bracket nodes `P`/`B` from coverage *candidates* **and | correct | unrelated use of the matched words |
| `docs/examples/research/rules.toml:230` | # goal it drops the bracket nodes `P`/`B` from coverage candidates and halts the | correct | unrelated use of the matched words |
| `docs/examples/research/rules.toml:265` | # credited. `child-type-exclude = ["planning", "breakdown"]` drops the bracket | correct | unrelated use of the matched words |
| `docs/examples/sdd/rules.toml:230` | # credited. `child-type-exclude = ["planning", "breakdown"]` drops the bracket | correct | unrelated use of the matched words |
| `docs/how-to/adopt-planning-bracket.md:163` | - **`child-type-exclude = ["planning", "breakdown"]`** — drops the bracket nodes | correct | unrelated use of the matched words |
| `docs/how-to/adopt-planning-bracket.md:393` | sinks are what `C` depends on; transitive reduction drops the now-redundant | corrected | "transitive reduction drops the now-redundant `C → B` anchor" now names the `jit dep add --reduce` that drops it |
| `docs/how-to/adopt-planning-bracket.md:394` | `C → B` anchor edge (`jit dep add --reduce <C> <sinks...>` when wiring by | corrected | part of the same sentence; `--reduce` is the path in both automated and hand wiring |
| `docs/how-to/custom-gates.md:477` | never an error, so a typo in your JSON silently drops the structured view | correct | unrelated use of the matched words |
| `docs/how-to/dependency-management.md:512` | ## Transitive Reduction | correct | section heading |
| `docs/how-to/dependency-management.md:516` | **What is transitive reduction?** | correct | defines transitive reduction |
| `docs/how-to/dependency-management.md:518` | The **minimal set of edges** that preserves reachability: | correct | defines transitive reduction |
| `docs/how-to/dependency-management.md:533` | The direct edge from A to C is dropped. C stays reachable from A through B. | correct | explains the definition's diagram |
| `docs/how-to/dependency-management.md:556` | ### Redundant Edges | correct | section heading |
| `docs/how-to/dependency-management.md:562` | With `--reduce`, JIT skips an already implied request. For example, given | correct | implied request skipped under `--reduce` |
| `docs/how-to/dependency-management.md:566` | jit dep add $TESTING $DESIGN --reduce  # skips the implied edge | correct | example of the skipped implied request |
| `docs/how-to/dependency-management.md:570` | edge and drops the shadowed edge. For example, suppose Testing depends | correct | shadowing request added, shadowed edge dropped |
| `docs/how-to/dependency-management.md:574` | jit dep add $IMPLEMENTATION $DESIGN --reduce  # adds this edge and drops Testing → Design | correct | example of the shadowing request |
| `docs/how-to/dependency-management.md:578` | pre-existing redundant edges elsewhere in the graph, and `jit validate --fix` | correct | validate reports pre-existing redundancy |
| `docs/how-to/dependency-management.md:579` | removes them. Dropping a redundant edge preserves reachability. To document | correct | validate --fix removes it |
| `docs/how-to/dependency-management.md:584` | **Strategy 1: Remove redundant edges manually** | correct | manual removal of a redundant edge |
| `docs/reference/cli-commands.md:965` | **Summary shape (`--summary`):** drops the description and the enriched | correct | unrelated use of the matched words |
| `docs/reference/cli-commands.md:1315` | plain-text checkers. Raw stdout is always kept alongside. | correct | unrelated use of the matched words |
| `docs/reference/cli-commands.md:1553` | jit dep add <FROM_ID> <TO_ID>... [--reduce] | correct | usage line |
| `docs/reference/cli-commands.md:1568` | With `--reduce`, JIT skips a requested edge already implied by another path. | correct | states the `--reduce` rule for implied and shadowing requests |
| `docs/reference/cli-commands.md:1584` | jit dep add $B $C --reduce  # adds B → C and drops A → C | correct | example of a shadowing request under `--reduce` |
| `docs/reference/cli-commands.md:1604` | found) with a graph-validation failure (cycle, or a rejected redundant edge) | correct | a rejected redundant requested edge |
| `docs/reference/cli-commands.md:2072` | \| (no arguments) \| Whole repository: integrity checks (broken dependencies, unknown gates, gate states na… | correct | validate checks transitive reduction |
| `docs/reference/configuration.md:425` | dependency deletion, type and derived-state repairs, transitive reduction by | correct | `jit validate --fix` performs transitive reduction |
| `docs/reference/glossary.md:65` | **Transitive Reduction**: Minimal set of dependencies | correct | defines transitive reduction |
| `docs/reference/storage-format.md:311` | a full save that drops the keys it never parsed. A writer that has the fields | correct | unrelated use of the matched words |
| `docs/reference/worktree-validate.md:325` | (transitively-reducible) edges, gate states whose named latest run has no | correct | validate reports redundant edges |
| `docs/reference/worktree-validate.md:398` | fixes, transitive-reduction violations, pending state transitions) and | correct | `--fix` repairs reduction violations |
| `docs/reference/worktree-validate.md:495` | isolated issue, a redundant edge, an unknown gate reference, a gate state | correct | validate reports a redundant edge |

## Found by reading the planning-bracket pages

These sentences rested on "the graph is always reduced" without matching a pattern:

| Location | Sentence | Verdict | Reason |
|---|---|---|---|
| `docs/concepts/planning-bracket.md:128-129` | Reduction drops any redundant `C → (non-sink)` edge. | corrected | now says a requested `C → (non-sink)` edge is implied by a sink edge and is rejected, or skipped under `--reduce` |
| `docs/concepts/planning-bracket.md:134-136` | … reduction removes that now-redundant direct edge automatically … | corrected | now names the `jit dep add --reduce <C> <sinks...>` that drops it |
| `docs/concepts/planning-bracket.md:125` | That shapes the spine edges: | corrected | restated: the bracket's edges are added by template application (reduce policy) and `jit dep add --reduce`, so the spine stays reduced on a repository `jit validate` passes |

## Outside the document set

- `crates/jit/src/cli.rs:951`, the `--reduce` help text ("Skip implied requests and drop existing
  edges the added dependencies bypass."): correct; unchanged.
- `.agents/skills/jit-planning-lead/references/bracket-spine.md:9` and `breakdown.md:75` wire
  `C → sinks` with `jit dep add --reduce`, which the corrected planning-bracket text relies on;
  `.agents/skills/jit-planning-lead/scripts/breakdown_manifest.py:112,437` say repository
  integrity requires a reduced graph, which `jit validate` enforces; both are correct.
