# Development Documentation Authoring Conventions

## Link Validation

`jit validate` reads every document an issue owns or references for broken
internal links and missing local assets, and reports each as a `document-link`
finding. `jit validate <issue-id>` checks that issue's documents only.

Each reference is checked at the version it names: a commit-pinned reference at
its commit, an unpinned one in the working tree. A pinned reference means a
pinned document's file, assets, and links keep resolving once the working tree
has moved past them.

A finding on a done, rejected, or archived issue's document is a warning; any
other is an error and fails validation with exit code `4`.

## Asset Management Patterns

### Pattern 1: Per-Document Assets (Recommended)

Store assets in a directory named after the document for easy co-movement:

```
.jit/docs/
  <issue-directory>/
    authentication-design.md
    authentication-design/
      auth-flow-diagram.png
      user-model-schema.png
```

**Markdown reference:**
```markdown
![Auth Flow](authentication-design/auth-flow-diagram.png)
```

**Benefits:**
- Assets are scheduled in the same plan as their document
- Easy to validate and keep together
- Clear ownership and organization
- Relative links stay valid when the documents root is relocated

### Pattern 2: Shared Assets (Use Sparingly)

Only use shared assets when truly needed by multiple documents:

```
<shared-asset-area>/
  system-architecture.png
.jit/docs/
  <issue-directory>/
    feature-a-design.md
  <other-issue-directory>/
    feature-b-design.md
```

**Link with root-relative paths:**
```markdown
![System Architecture](/<shared-asset-area>/system-architecture.png)
```

**Warning:** Shared assets require careful coordination. Use for:
- Architecture diagrams referenced by multiple features
- Common workflow diagrams
- Reusable technical illustrations

### Pattern 3: External Assets

For external resources:

```markdown
![Rust Book](https://doc.rust-lang.org/book/cover.png)
[GitHub Issue](https://github.com/org/repo/issues/123)
```

**Note:** External URLs are not checked; their availability is not guaranteed.

## Link Safety Guidelines

### ✅ Safe Patterns

**1. Relative links within same directory:**
```markdown
See [implementation](implementation.md) for details.
```

**2. Per-doc assets (named directory pattern):**
```markdown
![Diagram](my-design/architecture.png)
```

**3. Single-level parent reference:**
```markdown
See [design doc](../<sibling-issue-directory>/design.md).
```

**4. Root-relative links (for shared assets and cross-area references):**
```markdown
See [architecture](/dev/architecture/core-system-design.md) for context.
![Shared Diagram](/<shared-asset-area>/system-overview.png)
```

### ⚠️ Risky Patterns

**Deep relative traversal (2+ parent levels):**
```markdown
![Asset](../../diagrams/shared/diagram.png)
```

**Why risky:** Moving the document breaks the link.

**Better approach:**
- Use per-doc assets pattern instead, OR
- Use root-relative paths for intentionally shared assets and for anything
  outside the issue's own directory

### ❌ Avoid

**1. Absolute file system paths:**
```markdown
![Bad](/home/user/docs/image.png)  # NEVER DO THIS
```

**2. Relative links escaping repository:**
```markdown
[External](../../../other-repo/doc.md)  # AVOID
```

## Asset Types and Validation

### Local Assets

Images, diagrams, PDFs stored in the repository. A missing local asset is a
`document-link` finding.

**Example:**
```markdown
![Architecture Diagram](feature-x-design/architecture.png)
```

### External Assets

URLs to external resources. They are not checked; download and store critical
assets locally.

**Example:**
```markdown
![External Diagram](https://example.com/diagram.png)
```

## Internal Document Links

Links between documents are validated to ensure the target exists.

### ✅ Valid
```markdown
See [authentication design](authentication-design.md).
```

### ❌ Invalid
```markdown
See [nonexistent doc](missing.md).  # document-link: Document 'missing.md' not found
```

## Document Checklist

Before sharing a document, run validation for its issue:

```bash
jit validate <issue-id>
```

Exit code `0` means its documents are ready to share; exit code `4` lists each
broken link or missing asset to fix:

```text
error [document-link] document '.jit/docs/<issue-directory>/broken.md': broken link 'missing.md' (line 4): Document 'missing.md' not found (resolved to .jit/docs/<issue-directory>/missing.md)
Validation failed with 1 error(s)
```

Under `--json`, each finding is an entry of `error.details.findings` with
`rule: "document-link"`, its `issue_id`, `severity`, and `message`.

## Recommended Workflow

### During Development

1. **Create the document where its issue owns it** — `mkdir -p "$(jit doc dir <issue-id>)"`; `jit doc list <issue-id>` reports it without a reference
2. **Follow per-doc assets pattern** for new documents
3. **Name asset directory after document** (e.g., `my-design.md` → `my-design/`)
4. **Use relative links** for per-doc assets
5. **Use root-relative links** for intentionally shared assets
6. **Avoid deep relative traversal** (2+ `../`)

### CI/CD Integration

Whole-repository validation in a pull request check covers every issue's
documents, archived ones included:

```bash
jit validate --json > validation-results.json || {
  echo "error: validation failed"
  exit 1
}
```

## See Also

- [Development Documentation Index](index.md) - Where a new document goes
- [Documentation configuration](../docs/reference/configuration.md#documentation) - Issue document directories
- [Product Documentation](../docs/index.md) - User-facing documentation
