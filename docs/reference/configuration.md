# Configuration Reference

> **Diátaxis Type:** Reference

Complete reference for JIT configuration options.

For the portable recommended workflow, initialize with the `jit-dogfood`
package; the [Repository Profiles reference](profiles.md) owns how it is
obtained and applied, and its exact contract.
This page is the advanced manual surface for repositories that want to inspect
or customize individual settings.

**Quick links:**
- [Example config.toml](example-config.toml) - Full annotated example with all options
- [Schema Configuration](#schema-configuration) - Issue types, validation, namespaces
- [`[documentation]`](#documentation) - Development-area classification and issue document directories
- [Runtime Configuration](#runtime-configuration) - Lease enforcement, linked-checkout write policy, and claim coordination limits
- [`[storage]`](#storage-section) - Whether gate run records are repository data or machine-local

## Configuration Files

| File | Purpose |
|------|---------|
| `.jit/config.toml` | Repository config (schema + runtime) |
| `.jit/templates.toml` | Graph templates and their [role/anchor bindings](#template-bindings-jittemplatestoml) |

`.jit/config.toml` accepts only the keys this reference documents: a file holding any other key fails to load, with an error naming the key.

Priority (how the effective configuration is resolved for `jit config`): repository > hardcoded defaults. [`enforce_leases`](#enforce_leases) is repository-scoped and resolves from `.jit/config.toml` alone, for `jit config` and command execution alike. [`write_policy`](#write_policy) is read from `.jit/config.toml` alone, outranked only by its per-invocation override, and `jit config` does not report it. The [`[coordination]`](#coordination-section) limits are repository-scoped like `enforce_leases`: they resolve from `.jit/config.toml` alone, then the built-in defaults, for `jit config` and `jit claim acquire` alike.

---

## Schema Configuration

These settings define how issues are organized and validated. See [example-config.toml](example-config.toml) for full annotated examples.

### `[version]`

```toml
[version]
schema = 2
```

Schema version. Required for newer features like namespace registry and documentation lifecycle.

### `[documentation]`

<!-- jit:shipped-documentation-policy:begin -->
```toml
[documentation]
development_root = "dev"
archive_root = "dev/archive"
managed_paths = ["dev/active", "dev/studies", "dev/sessions", "dev/plans", "dev/presentations", "dev/design", "dev/benchmarks", "dev/experiments"]
permanent_paths = ["dev/architecture", "dev/eval", "dev/vision", "dev/index.md", "dev/TESTING.md", "dev/authoring-conventions.md"]
```
<!-- jit:shipped-documentation-policy:end -->

Controls document lifecycle management. The table above is the one a repository
receives by applying the `jit-default` profile package, rendered from that
package's `[documentation]` contributions, the single source of the
classification; `jit config get documentation` reports the table a repository is
running under. A repository that declares no `[documentation]` table and applies
no package carrying one classifies no area, so archival has nothing to move or
copy until the table names something.

Path vocabulary is repository policy: an adopter reclassifies any area, adds
areas of their own, or drops a convention entirely, and every command reads the
table in front of it. This repository's `.jit/config.toml` is the dogfood policy
under which jit itself is developed and must not be read as the shipped
declaration.

#### Development-area classification

An area's class states what archival does to the artifacts inside it, and it
follows from what the area holds. A managed area holds revision-specific work
products of one issue, so archiving that issue takes them with it: selected
documents in `managed_paths` move to the archive mirror. A permanent area holds
living documentation, a configured item-kind source, or a documented invocation
path, so its source stays where readers and configuration already point:
selected documents in `permanent_paths` are retained in place with no mirror
copy, so no frozen second copy of a living document exists. The table above assigns each shipped area to one of the two
classes.

`development_root` is the outer boundary of both. A document it does not
contain is retained exactly where it is — the plan schedules no destination for
it, and artifact discovery stops following its links rather than drawing what it
cites into the plan — so declare managed and permanent areas inside the
development root. This is what keeps an archive from relocating source files,
scripts, agent assets, and repository-root documents that a development
document happens to link, and it applies whichever area claims the path.

An entry in either path list names a directory or an individual file. A
directory entry classifies every artifact beneath it; a file entry classifies
exactly that one path. Development-root documents that belong to no area are
therefore listed one file at a time, since an entry for the root itself would
classify every area under it and collapse the managed/permanent split.

#### Archival policy completeness

Dependency-aware `jit archive document` and `jit archive container` planning
and `--execute` classify this table by authored completeness. The read-only
`jit archive candidates` report consumes the same policy: for every candidate
it derives and reports `configured`, `incomplete`, or `unconfigured`, without
authorizing execution or substituting accessor defaults. For target planning
and execution, mutation-authorizing policy is `configured` only when all three
of these keys are explicitly present:

| Required key | Archive-planner meaning |
|--------------|-------------------------|
| `managed_paths` | Repository-relative component roots whose selected artifacts may relocate |
| `permanent_paths` | Repository-relative component roots whose source artifacts must remain |
| `archive_root` | Repository-relative root for proposed destinations; artifact paths beneath it are relative to `development_root` as specified by [Archive planning and execution](cli-commands.md#archive-planning-and-execution) |

If the table is absent, plans report `unconfigured`. If it exists but any of
the three keys is absent, previews report `incomplete`. Both statuses make a
plan ineligible and make `--execute` refuse mutation. Explicit empty
arrays still count as authored fields; their policy meaning is deliberately
different from an omitted key.

The `DocumentationConfig` accessors return only declared values, except that
`citation_scan_roots` derives its absent-key fallback from the same table's
declared development root and permanent paths. Archive planning and execution
never use an unauthored policy to claim eligibility. This prevents a partial
policy from silently authorizing mutation.

#### Issue document directories

Each issue owns one document directory, `<data root>/docs/<short-id>-<slug>`,
or `<data root>/docs/<short-id>` for an issue created without a slug. The slug
is chosen at creation (`jit issue create --slug`, or a batch entry's `slug`)
and stored on the issue, so a later change to its title, labels, dependencies,
or state leaves the directory where it is. Filenames carry no short-id prefix:
the directory already names the issue, so each file names its own document
(`plan.md`, `breakdown.json`).

`root` replaces `<data root>/docs` with another directory, a path relative to
the code checkout root:

```toml
[documentation]
root = "notes/issues"
```

An absolute `root`, or one that climbs out of the repository, fails
configuration load with an error naming it. `root` names a code checkout
directory; one inside the data root fails when an issue's directory is
resolved. `root` is the only
`[documentation]` key that places issue documents.

`jit doc dir <id>` prints the directory, which is how a caller obtains the
path instead of composing the name; it substitutes straight into a command, as
in `mkdir -p "$(jit doc dir <id>)"`. The answer is a name rather than a reading
of the tree, so it resolves the same before anything is written there, and the
engine never writes into the directory itself.

Every file under the directory is one of the issue's documents, with no
`jit doc add`: `jit doc list` reports it labelled `owned` beside the issue's
`external` references, and `jit issue show`, the `JIT_ISSUE_DOCS` value gates
receive, `jit doc show`, `history`, `diff`, `jit doc check-links`, and the
server's document routes and single-issue read report the same listing. An
explicit reference names a document outside the directory; `jit doc add`
refuses a path inside it.

A template node places its document in its container's directory through the
`{container.dir}` token — see [Node document fields](#node-document-fields).

#### Citation scan roots

`citation_scan_roots` names the repository-relative roots an in-content
citation scan reads: it matches a moving artifact's path wherever a scanned
file's text names that path whole — a shell-script line, a doc comment, an
inline code span, or a markdown link target alike — and passes over text naming
a longer path that ends with it, such as the archived destination a repointed
citation names. A Markdown link, inline or by reference, is also resolved from
the citing file's directory, so a relative link such as `[plan](plan.md)` cites
the path it reaches. Each entry is a directory, reaching every file beneath it, or
an individual file, reaching exactly that path, matched the same way as
`managed_paths` and `permanent_paths` above. The key is optional; a bare
repository has no `[documentation]` table, so this key is absent until a
profile package or repository-authored declaration supplies it. An absent key
resolves to the development root together with `permanent_paths` (both shown
above). An authored list replaces that default outright rather than extending it,
and its entries need not lie under
the development root, since a citation a move can break may live wherever the
repository writes it. Like `root`, the key is not part of the
three-key completeness that authorizes archival mutation, so omitting it
leaves archive eligibility unchanged.

### `[type_hierarchy]`

```toml
[type_hierarchy]
types = { milestone = 1, epic = 2, story = 3, task = 4 }
strategic_types = ["milestone", "epic"]

[type_hierarchy.label_associations]
milestone = "milestone"
epic = "epic"
story = "story"
```

| Field | Description |
|-------|-------------|
| `types` | Type name → hierarchy level (lower = more strategic) |
| `strategic_types` | Types shown in `jit query strategic` |
| `label_associations` | Type → membership label namespace mapping |

The hierarchy is repository configuration: its type names are not a fixed JIT
vocabulary. The `jit-default` package declares the four types shown above. This
repository's dogfood configuration additionally declares `bug` and
`enhancement`; those are local choices, not package declarations.

Omit the table and the repository has no hierarchy: no type name is known, the
queries that resolve tiers resolve none, and neither the `type-hierarchy-known`
rule nor any workflow profile's type-hierarchy warnings have a subject.

### `[validation]`

```toml
[validation]
strictness = "loose"
default_type = "task"
content_format = "markdown"
```

| Field | Description |
|-------|-------------|
| `strictness` | Repo-wide enforcement modulator: `"strict"`, `"loose"`, `"permissive"` |
| `default_type` | Auto-assign when no type:* label |
| `content_format` | Default body parser: `"markdown"`, `"html"`, `"xml"` |

The defaults applied when `strictness` or `content_format` is absent are listed
in [Runtime Defaults](runtime-defaults.md).

**Strictness** globally modulates which rule violations block a write or state
transition, layered on top of each rule's per-rule `enforce` flag and `severity`
(defined in `rules.toml`). It never changes a rule's severity or `enforce` flag —
only the block/allow decision:

- `strict` — any violation blocks, whether a warning or an error, enforced or not.
- `loose` — only an enforced error blocks; every other finding is an
  advisory warning.
- `permissive` — nothing blocks; every violation is reported as an advisory
  warning.

An unrecognized value is rejected. Under `--force`, a blocked write or transition
proceeds and the bypass is logged, at every level.

> **Validation enforcement lives in `.jit/rules.toml`.** A bare `jit init`
> receives only the `label-format` rule. Registry-derived rules for the
> namespace registry, type-hierarchy membership, and per-namespace uniqueness
> appear when the repository declares the corresponding `[namespaces]` or
> `[type_hierarchy]` tables; custom rules are authored there as well. The
> `orphan-leaf` and `strategic-consistency` workflow warnings arrive with the
> workflow package when it is installed.
> The built-in rules marked `origin = "default"` derive their assertions and
> membership from the `[namespaces]` / `[type_hierarchy]` registry in
> `config.toml` at load. Missing default rows still apply, including when
> `rules.toml` is empty or holds only custom rules. Registry edits take effect
> on the next command; `schemas/default-*.json` files are projections.
> The next successful config write (`jit config set` or re-init), or
> `jit validate --fix`, restores missing default rows in `rules.toml`, removes
> defaults the registry no longer derives, and refreshes their assertions and
> schema projections. Custom rules and existing default rows' policy edits
> (`severity`, `enforce`, `when`, and `description`) are preserved.
>
> To disable a default rule, keep its `origin = "default"` row and set
> `severity = "off"`. Deleting the row does not disable it. A custom rule cannot
> take a derived default's name: rule names are addresses (`@/rule/<name>`), so
> such a collision is a configuration error. Under `loose`
> strictness, `enforce = false` only stops the rule blocking writes: it still
> reports findings, and an error-severity finding still fails `jit validate`.
> `strict` strictness can block even unenforced findings, as described above.

### `[namespaces.*]`

```toml
[namespaces.epic]
description = "Epic membership"
unique = false
examples = ["epic:auth", "epic:docs"]
```

Declare label namespaces (taxonomy: `description`, `unique`, `examples`). The
registry drives the `namespace-registry` and `namespace-unique-<ns>`
rules. Allowed-value enums, value patterns, and required-ness are NOT configured
here — author them as rules in `.jit/rules.toml`.

Omit the table and the registry is empty: neither rule is written, so no rule or
schema enumerates a namespace the repository never declared.

Rule names are colon-free slugs (`namespace-registry`, `namespace-unique-team`,
`label-format`, etc.). A rule's origin (`default` for the built-in rules,
`bracket` for those a bracket criterion installs) is a separate `origin` field
on its `.jit/rules.toml` entry, not part of its name. Every rule is addressable
at `@/rule/<self-id>` (`self-id` being its `name`), e.g. `@/rule/label-format`.

### `[projection.<name>]`

```toml
[projection.invariants]
kind = "invariant"
mode = "region"
target = "AGENTS.md"
style = "id-anchor"

[projection.rules-and-gates]
kind = ["rule", "gate"]
mode = "separate-file"
target = "docs/reference/rules-and-gates.md"
style = "full"
```

Declare a documentation projection: `jit project render` writes one or more
addressable item kinds into a documentation file, keeping the rendered copy in
sync with the kind's declared source of truth — a TOML registry for
registry-first kinds, a markdown document for markdown-first kinds — so a
hand-maintained duplicate never drifts. The mechanism is generic — any
project-scoped kind projects this way. Fields:

| Field | Values | Meaning |
|-------|--------|---------|
| `kind` | a kind name, or an array of names | **Required.** The addressable item kind(s) to render (e.g. `"invariant"`, or `["rule", "gate"]`); an array must name at least one kind — an empty list is rejected at parse. Every kind must be project-scoped; issue-scoped kinds are not renderable. |
| `mode` | `region` \| `separate-file` | `region` rewrites only the delimited block inside an existing `target`, byte-preserving everything outside it; `separate-file` writes the whole `target` file. The default is listed in [Runtime Defaults](runtime-defaults.md). |
| `target` | repo-relative path | **Required.** The documentation file written. There is no default — a projection with no `target` is an error. |
| `style` | `id-anchor` \| `full` | `id-anchor` renders generic `- **{self-id}** — {text}` bullets and works for any project-scoped kind; `full` renders the built-in rich views (severity/enforcement metadata) and is limited to the registry kinds whose declared `source` is exactly the invariant store (`.jit/invariants.toml`) or exactly the rule + gate stores together (`.jit/rules.toml` + `.jit/gates.toml`) — the only sources with a whole-file renderer. A markdown-first kind, or a registry kind whose source points elsewhere, must use `id-anchor`. The default is listed in [Runtime Defaults](runtime-defaults.md). |
| `region-begin` / `region-end` | marker strings | `region`-mode delimiters. The defaults, derived from the projection name, are listed in [Runtime Defaults](runtime-defaults.md). |

Run `jit project render` (optionally `--name <name>` for one) after editing a
projected kind's source of truth — its registry, or its markdown document for a
markdown-first kind; `jit validate` reports a stale target. This repository's own
three projections (`invariants`, `charter`, `rules-and-gates`) are repo-local
configuration, not a shipped default.

### Template bindings (`.jit/templates.toml`)

A `[[template]]` names its own nodes with arbitrary `role`s and its own anchor
slots with arbitrary `name`s. Three of those names carry MEANING for the bracket
tooling, and the top-level `[roles]` and `[anchors]` tables tell jit which ones:

```toml
# .jit/templates.toml
[roles]
planning  = "spec"     # the role of the node that holds the plan
breakdown = "split"    # the role of the node that holds the fan-out

[anchors]
container = "target"   # the anchor `jit apply <template> <container>` auto-binds

[[template]]
name       = "plan"
applies_to = ["epic"]
  [[template.anchors]]
  name = "target"
  [[template.nodes]]
  role = "spec"
  type = "planning"
  # ...
```

| Key | Default | What it binds |
|-----|---------|---------------|
| `roles.planning` | `planning` | The node whose `doc` gives the plan document's location, whose first gate is the plan-quality gate bracket breakdown requires, and whose `type` locates the applied bracket's planning node |
| `roles.breakdown` | `breakdown` | The node bracket breakdown consumes, whose type bounds `jit validate --scope`, and which `jit apply --force` locates the applied bracket by |
| `anchors.container` | `container` | The anchor `jit apply <template> <container>` binds to its positional `<container>` argument, so no `--anchor` flag is needed |

Both tables are optional, and so is each key within them. A repository that names
its roles and anchor the default way declares neither table. The defaults are the
`DEFAULT_PLANNING_ROLE`, `DEFAULT_BREAKDOWN_ROLE`, and `DEFAULT_CONTAINER_ANCHOR`
constants in `crates/jit/src/templates.rs`, which are their single source of
truth.

A binding names a role or anchor; it never invents one. If `roles.breakdown` names
a role no template node declares, that template simply has no breakdown node, and
the commands that need one say so.

A template names its gates; see
[Graph Template Registry](storage-format.md#graph-template-registry).

These bindings are the only names the bracket tooling reads from configuration.
Everything else a template refers to by role names it in place: a
`[[template.transforms]]` entry carries its own `role` field naming the node it
targets, so `move-upstream-to-role` moves the container's pre-apply upstream
dependencies onto whichever declared role that entry names.

#### Node document fields

A `[[template.nodes]]` entry's `doc` names the document the created node carries.
The `{container.dir}` token inside `doc` interpolates to the repository-relative
document directory the container owns
([Issue document directories](#issue-document-directories)), so
`doc = "{container.dir}/plan.md"` names the plan inside the container's own
directory with the filename naming the document alone.
`jit doc dir <container>` prints the directory the token resolves to.

### Rule selectors (`.jit/rules.toml` `when`)

Each rule's `when` table selects which issues it applies to. All present
dimensions are AND-combined; an empty `when` matches every issue. The full
authoring guide is in
[How to define validation rules](../how-to/validation-rules.md); the selector
grammar is:

| Key            | Type            | Matches issues…                          |
|----------------|-----------------|------------------------------------------|
| `type`         | string          | whose `type:<value>` label equals this   |
| `label`        | string          | carrying this label; supports `ns:*`      |
| `state`        | string or list  | in one of these lifecycle states         |
| `has_doc_type` | string          | with a document of this `doc_type`        |

The `state` predicate accepts a single state or a list of states and matches
when the issue is in any of them:

```toml
when = { type = "epic", state = "in_progress" }              # single state
when = { state = ["ready", "in_progress", "gated"] }         # any of several
```

Valid state tokens: `backlog`, `ready`, `in_progress`, `gated`, `done`,
`rejected`, `archived`. An unknown state name is rejected at load with an error
naming the rule and listing the valid tokens.

### Graph rule scope semantics (`.jit/rules.toml` `scope`)

Several graph rule kinds accept a `scope` key in their `assert` table that
controls which issues are consulted when resolving labels or checking uniqueness.
The three scope values and the kinds that accept them are:

| Scope value | Meaning                                 | Accepted by         |
|-------------|-----------------------------------------|---------------------|
| `"linked"`  | Only issues linked by a dependency edge | `label-reference`   |
| `"global"`  | Any issue in the repository             | `label-reference`   |
| `"all"`     | Any issue in the repository (repo-wide) | `label-uniqueness`  |

**`"linked"` vs `"global"` (label-reference):** `scope = "linked"` constrains
reference resolution to issues connected by a dependency edge in either
direction. `scope = "global"` (the default) resolves against any issue in the
repository. Use `"linked"` when a reference should only resolve within the same
epic's dependency graph; use `"global"` when the reference must resolve globally
regardless of graph structure.

**`"all"` (label-uniqueness only):** `"all"` is reserved exclusively for
`label-uniqueness`. It means "across the entire repository" and is the only
permitted scope for that kind. `"all"` is a distinct token from `"global"` to
keep the two semantics explicit: `label-reference`'s `global` resolves
references; `label-uniqueness`'s `all` detects ownership collisions.

**Transition-time limitation:** rules that use `scope = "all"` (i.e.
`label-uniqueness`) run ONLY in `jit validate`. They are skipped at transition
time because transition enforcement evaluates only the issue's dependency
neighborhood, not the whole repository, and repo-wide uniqueness cannot be
determined from a neighborhood slice. `label-reference` with `scope = "global"`
is similarly skipped at transition time for the same reason. Run `jit validate`
after adding or changing labels that are subject to uniqueness rules.

---

## Runtime Configuration

### `[worktree]` Section

This section carries the code root, lease enforcement for issue-record writes
and the write-policy stance governing state-mutating commands run inside a
linked non-primary checkout. Commands apply all three.

```toml
[worktree]
root = ".."                # Code root, relative to the data root
enforce_leases = "strict"  # Lease enforcement level
write_policy = "refuse"    # Linked-checkout write-policy stance
```

#### `root`

[Data and Worktree Roots](storage-format.md#data-and-worktree-roots) documents
the code root: its derived default, `JIT_WORKTREE_ROOT` precedence and
validation.

#### `enforce_leases`

| Value | Description |
|-------|-------------|
| `"strict"` | Refuse a write to an issue anyone but the writer holds an active lease on; a writer with no identity holds none. A write to an unleased issue succeeds |
| `"warn"` | Warn where `strict` would refuse, and allow the write |
| `"off"` | No lease enforcement |

Leases remain the way to claim exclusive work: acquire one with `jit claim acquire`.

The mode is read from the repository's own `.jit/config.toml` only: `off`
with no `[worktree]` section, the [default mode](runtime-defaults.md) when the
section omits the key, and the declared value otherwise. `jit config show`, `jit config get`, and write
commands all resolve it by this rule; environment variables do not change it.

Every user-requested write to an existing issue follows this lease rule:
`strict` refuses if another agent holds an active lease on any issue the write
targets; `warn` reports the conflict and allows the write, and `off` skips the
check. Unleased targets need no lease. This rule applies to issue updates
(including bulk updates), `dep add` and `dep rm`, assign and unassign, template
application, and gate operations that target existing issues, including
gate-definition changes that affect issues requiring the gate.

`jit issue claim` has a separate claim-availability check that refuses another
agent's active lease regardless of this mode. `jit issue release` is a timeout-
recovery exception: it requires a reason, and its event records who released
the assignee.

System-derived writes do not check leases on the issues they update. This
includes readiness corrections of dependents, dependent rewrites after
dependency deletion, type and derived-state repairs, transitive reduction by
`jit validate --fix`, `jit archive --execute` on a terminal target, and replay
of already-committed work by `jit recover`.

Enforcement happens when a mutation is written; no git hook checks leases, so a
hand edit of an issue record is not caught at commit.

#### `write_policy`

| Value | Description |
|-------|-------------|
| `"refuse"` | Refuses state-mutating commands run inside a linked non-primary checkout |
| `"allow"` | Permits state-mutating commands run inside a linked non-primary checkout |

With no `[worktree]` section, and with the section present but `write_policy`
omitted, the declared stance is the [default stance](runtime-defaults.md).
Unlike `enforce_leases`, both cases resolve identically.

Under the refusing stance, a command that would open a repository mutation
session inside a linked non-primary checkout fails with
`LINKED_CHECKOUT_WRITE_REFUSED` (see [Error Codes](error-codes.md)) before any
repository write, lock, lease, or event append: that checkout's store and event
log are left exactly as they were, and the refusal names the checkout, the
stance that refused it, and both ways to permit the operation. Read-only
commands, commands in the primary checkout, and commands outside version
control are unaffected by either stance. A
[relocated store](storage-format.md#data-and-worktree-roots) belongs to no
linked checkout, so the policy does not govern writes to it.

The classifier is deliberately broader than the divergent-store hazard that
motivates it: a command that writes only the shared control plane or
machine-local runtime state still counts as state-mutating and is still
refused. Over-refusing that class is the chosen behaviour.

The stance is a repository-scoped policy read from `.jit/config.toml`, and
`jit config get` and `jit config show` do not report it. The one override is
the per-invocation
[`JIT_WORKTREE_WRITE_POLICY`](#jit_worktree_write_policy) below.

This repository declares the allowing stance (see `.jit/config.toml`),
recording its intent that linked agent checkouts continue to mutate their
local `.jit/` stores.

##### `JIT_WORKTREE_WRITE_POLICY`

One invocation's write stance, which takes precedence over whatever the
repository declares. It accepts the same two tokens as the key,
case-insensitively and through the same parser; an unrecognised token fails the
invocation and names the accepted tokens. Unset supplies no override, leaving
the declared stance in force.

Setting it to `"allow"` permits one state-mutating command that the repository's
declared stance would otherwise refuse; setting it to `"refuse"` withholds
permission the repository's declaration would otherwise have granted.

An override that permits leaves an audit trail. When a state-mutating command
runs inside a linked non-primary checkout whose declared stance is `"refuse"`
and this variable resolves the invocation to `"allow"`, the mutation records a
`linked_checkout_write_overridden` event (see the
[event reference](events.md)) naming the checkout, the declaration that would
have refused, and the override that permitted the invocation. That event
publishes with the mutation as one redo record
([Publication and Recovery](storage-format.md#publication-and-recovery)), so the
two become durable together or neither does.

Two cases record nothing, because no override outranked a refusal in either:
setting the variable to `"refuse"`, and running under a repository that already
declares `"allow"`.

### `[coordination]` Section

The two limits below are enforced when `jit claim acquire` creates an
indefinite (`--ttl 0`) lease.

```toml
[coordination]
max_indefinite_leases_per_agent = 3
max_indefinite_leases_per_repo = 12
```

#### `max_indefinite_leases_per_agent`

Maximum indefinite (TTL=0) leases per agent. The default is listed in
[Runtime Defaults](runtime-defaults.md).

#### `max_indefinite_leases_per_repo`

Maximum indefinite leases across the entire repository. The default is listed in
[Runtime Defaults](runtime-defaults.md).

These two limits are the only `[coordination]` keys. Claim timing is not configurable: a
timed claim takes its duration from `jit claim acquire --ttl`, defaulting to
the built-in claim lease TTL, and an indefinite lease becomes stale once its
last `jit claim heartbeat` is older than the built-in claim stale threshold.
Both values are listed under
[Runtime coordination defaults](#runtime-coordination-defaults).

### `[storage]` Section

```toml
[storage]
gate_run_records = "machine-local"
```

#### `gate_run_records`

| Value | Description |
|-------|-------------|
| `"repository"` | Gate run records are repository data. `jit validate` reports a gate state naming an absent run record as a `gate-run-reference` error |
| `"machine-local"` | Gate run records are evidence local to the machine that wrote them. The data root's ignore region lists `gate-runs/`, and validation reports no absent run record |

An absent section or key means `"repository"`. Gate verdicts in issue records
are repository data under either value. The declaration is read from
`.jit/config.toml` alone; `jit config get storage.gate_run_records` reports
it. Initialization, `jit config set` and `jit validate --fix` compose the
ignore region from it. [Gate Run Records](storage-format.md#gate-run-records)
states how readers and validation treat an absent run record.

### Runtime coordination defaults

The built-in lock, recovery-cleanup, and claim lease defaults, each with its
unit and operational scope, are listed in
[Runtime Defaults](runtime-defaults.md). That reference is
projected from `crates/jit/src/runtime_defaults.rs`, the single source those
defaults are read from, so the values there never drift from the code.

## Agent Identity (`~/.config/jit/agent.toml`)

`~/.config/jit/agent.toml` holds an agent's persistent identity. It is read by
agent-id resolution only and sets no configuration key.

```toml
[agent]
id = "agent:my-agent"
created_at = "2026-01-01T00:00:00Z"
description = "My development agent"
```

### `[agent]` Section

#### `id`

Agent identity in `type:identifier` format. Examples:
- `agent:copilot-1`
- `human:alice`
- `ci:github-actions`

**Environment override:** `JIT_AGENT_ID`

#### `created_at`

ISO 8601 timestamp when this identity file was created.

#### `description`

Human-readable description of this agent.

`[agent].id` is the active persistent identity source (after an explicit CLI
identity and `JIT_AGENT_ID`). All three fields are required, and any other key
or section fails to load with an error naming it.

## Environment Variables

| Variable | Description | Valid Values |
|----------|-------------|--------------|
| `JIT_AGENT_ID` | Agent identity | `type:identifier` |

## Config Commands

### Show Effective Config

```bash
jit config show
```

Renders the snapshot `jit config get` walks: every section, in the form its key
path resolves to below.

### Get Single Value

```bash
jit config get <dotted.key>
```

Resolves a dotted key against the WHOLE configuration surface — type
hierarchy, label namespaces, item kinds, documentation paths, validation
settings, project identity, schema version, and the repository-scoped
worktree and coordination settings below — via a generic path walk,
not a hand-maintained list of recognised keys. A dotted path mirrors
`config.toml`'s own structure, including a section's kebab-case keys (e.g.
`item_kinds.<name>.id-pattern`) and a user-declared map's own entries (e.g.
`namespaces.type.unique`). An intermediate key returns the whole subtree at
that point (`jit config get documentation` prints the entire section) rather
than erroring.

```bash
jit config get worktree.enforce_leases
jit config get coordination.max_indefinite_leases_per_agent
jit config get type_hierarchy.strategic_types
jit config get documentation.development_root
jit config get namespaces.type.unique
```

Every section resolves from the repository's `config.toml` alone.
`worktree` and `coordination` fill omitted keys with built-in defaults; every
other section reports exactly what the repository declares, and an absent
section resolves to `{}`.
`templates` and `invariants` are not part of this surface (they load from
sibling files, not `config.toml`); read the graph templates in
`.jit/templates.toml`, and see `jit item list --kind invariant`.

An unknown key exits `2` (`INVALID_ARGUMENT`): an unknown top-level key
names the valid sections, an unknown nested key names the missing segment
and its resolved parent; see the [machine-readable failure
contract](cli-commands.md#cli-json-contracts).

```bash
jit config get bogus_section
# Error: unknown config key 'bogus_section'; valid top-level sections: ...
```

### Set Value

```bash
jit config set worktree.enforce_leases warn
```

`jit config set` writes the repository config and refuses an edit after which
the file would not load, leaving the file unchanged.

### Validate Config

```bash
jit config validate
```

See the [command-specific `config validate` mapping in the generated exit-code
reference](exit-codes.md#command-specific-mappings) for its outcomes.

## Example Configurations

See [example-config.toml](example-config.toml) for a complete annotated template.

**Common patterns:**

| Use Case | Key Settings |
|----------|--------------|
| Single agent | Defaults work, no config needed |
| Multi-agent team | `enforce_leases = "strict"`; acquire a lease to claim exclusive work |
| CI/CD | Set `JIT_AGENT_ID` when a command needs an agent identity |
| Solo dev | `enforce_leases = "warn"` for flexibility |

## See Also

- [Example config.toml](example-config.toml) - Full annotated configuration
- [Tutorial: Parallel Work](../tutorials/parallel-work-worktrees.md)
- [How-to: Multi-Agent Coordination](../how-to/multi-agent-coordination.md)
