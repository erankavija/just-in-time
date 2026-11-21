## Project Invariants

<!-- jit:invariants:begin -->
_No invariants declared._
<!-- jit:invariants:end -->

## JIT workflow

- Treat `.jit/` as repository-owned workflow configuration and issue data.
- Read `.jit/reference/content-standards.md` before authoring issues or planning documents.
- Derive hierarchy, templates, gates, namespaces, and documentation paths from repository configuration.
- A label means what its `[namespaces.<ns>]` declaration in `.jit/config.toml` says it means; read that declaration before judging what a label on an issue claims.
- Use `jit issue status`, `jit query available`, and the dependency graph to select and sequence work.
- Give every issue verifiable success criteria and a place in the dependency graph: a parent depends on its children.
- Claim an issue before working on it. Change its scope only after its owner approves and its criteria are updated.
- Run the configured gates before completing an issue; a passing review placeholder is advisory evidence only.
- Commit tracker state (`.jit/`) apart from code changes.
- Save each issue document in the directory `jit doc dir <id>` resolves, where it is listed without a reference; link a document kept elsewhere with `jit doc add`.
