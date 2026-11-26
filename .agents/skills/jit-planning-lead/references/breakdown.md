# Breakdown

Create the complete child graph from one manifest. For bracketed containers the
approved JSON manifest is authoritative; never reinterpret Markdown.

## 1. Discover the contract

1. Run `jit recover` and `jit validate`. Read the parent and the documents in
   the directory `jit doc dir <parent>` resolves. Get the store from
   `jit worktree info --field data_root`; read its `config.toml`,
   `templates.toml`, gate registry/presets, rules, and
   `reference/content-standards.md`.
2. A parent is bracketed only when a live template applies to its configured
   type. Otherwise use the plain path. Derive node types, gate names, membership
   namespaces, and finest-tier types; hardcode none.
3. For bracketed work, locate scaffold nodes `P` and `B` and require P's plan
   review passed. `breakdown.json` is in the directory `jit doc dir <C>`
   resolves. If the approved work has only Markdown, stop with: “Missing
   authoritative breakdown manifest; author and review `breakdown.json` first.”
4. For plain work, dispatch the analyst with
   [breakdown-analysis-prompt.md](breakdown-analysis-prompt.md). It writes the
   same manifest format, which passes the
   [validation sequence](planning-rules.md#validation-sequence) before anything is
   created.

## 2. Instantiate

For bracketed work, run once:

```bash
scripts/breakdown_manifest.py instantiate "$DIR/breakdown.json" \
  --container <C> --breakdown <B> --planning <P> \
  --rehome <external-issue>=<manifest-key> ... --map "$DIR/key-map.json"
```

It refuses a manifest whose digest differs from the one P's passed plan review
reports, creates every entry in one `jit issue batch-create`, makes each manifest
source depend on `B` and `C` depend on each sink (which removes the scaffold's
`C → B` anchor), adds each `--rehome` edge from the plan's Decisions, records the
wiring and key→id map in `key-map.json`, and prints
`faithful` or every mismatch between the manifest and the stored graph. Any
mismatch is a hard stop.

For plain work, run `jit issue batch-create --from-json <manifest> --json`, then
make the parent depend on the manifest sinks unless the live ruleset defines
another containment shape.

## 3. Review

Run `jit validate`, then the configured coverage and breakdown-review gates on
`B`. After any later edit to a created issue, rerun
`scripts/breakdown_manifest.py verify "$DIR/breakdown.json" --map "$DIR/key-map.json"`;
drift from the manifest fails. To change the work, edit the manifest and return to plan
review. Escalate by [planning-rules.md](planning-rules.md#approval-and-escalation).

## 4. Report

Report the manifest path, issue/edge counts, key→id map path, re-homed
dependencies, and gate outcomes. Commit JIT state in the repository's required
state-only batches.
