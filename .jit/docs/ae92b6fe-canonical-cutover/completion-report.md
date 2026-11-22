## Epic Complete: Superseded representations and the tests that pin them are removed (ae92b6fe)

Every superseded representation the audit found is gone: the code paths that accepted it, the tests that pinned it, and the prose that described it. This repository's store is rewritten to the canonical shapes. Per the owner's ruling there is no migration boundary or compatibility flag. The final dispositions are in [audit.md](audit.md).

### Success Criteria

- [x] REQ-01 audit document with every site, disposition, and method — delivered by f5c9711b, 147180f6
- [x] REQ-02 no test pins a superseded representation; seed tests deleted — delivered by 3e06a913, 4d23b916, 125fe588, 52de26ed, f93f5bc4, ac83353e, f5c9711b, 147180f6
- [x] REQ-03 tolerated-only fields required; remaining optional fields state their absence meaning — delivered by 4d23b916, 3e06a913, 87866586
- [x] REQ-04 container labels resolve by exact short id only — delivered by 125fe588
- [x] REQ-05 no template branch for an earlier bracket shape — delivered by 52de26ed
- [x] REQ-06 timestamp migration scripts deleted, no conversion script remains — delivered by 9b7b3234
- [x] REQ-07 no fixture documented as backward compatibility; executor fixture documents its enforcement mode — delivered by e17c9607
- [x] REQ-08 plain-text gate runs described as a supported shape — delivered by 87866586
- [x] REQ-09 dangling dependencies documented by external edits or merge damage — delivered by e17c9607
- [x] REQ-10 rule prose describes current behaviour; validation output unchanged — delivered by 4b83b804
- [x] REQ-11 `## Success Criteria` is the only criteria heading in standards, code, and store — delivered by f3563b3c, f5c9711b
- [x] REQ-12 store loads and validates; superseded stored records rewritten with their tolerance removal — delivered by 4d23b916, f3563b3c, 3e06a913
- [x] REQ-13 watch words only name current concepts, each listed in the audit — delivered by 9b7b3234, 4b83b804, 87866586, e17c9607, f5c9711b, 147180f6

### Key Decisions

- DEC-1..DEC-12 in [plan.md](plan.md). They cover scope exclusions (versioning, declared input sugar, unknown-key tolerance), the archived-document classes for the word sweep (DEC-11), and the retained kind-segment repair hint, which is owned by epic a03fc676.
- Stored records are rewritten by one-off tooling kept out of the repository. Each rewrite lands as tracker commits apart from code.
- Five document references on non-`.md` paths carry no `format`, and current content detection reads them as markdown. They are outside 3e06a913 REQ-04 and are recorded in the audit.
- The audit found the standards scan/fix self-tests still pinning `## Acceptance Criteria` as a negative fixture (added by f3563b3c). Under the deletion ruling, the fixture now uses `## Notes`, which proves the same current scoping property.
- The published `ErrorResponse` schema declared a `success` flag and a singular `suggestion` that the serializer never writes. It now declares `details` and `suggestions`, and a test ties it to `JsonError` serialization (147180f6).
- Record fidelity was confirmed with a binary built from the merged tree. The installed dogfood binary predates the strict gate-run comparison.

### Escalations

- D-30 conflicted with REQ-06 over the manual claims-move procedure. The owner chose option (a): delete the procedure and amend D-30, with abandoned claims state re-acquired as leases. Applied in 9b7b3234.
- 21 terminal records held an assignee with no `claimed_at` and no recorded claim (3e06a913). The owner chose to clear the assignee and invent no timestamp. Applied in 3e06a913, with the ruling recorded in its Notes. The former assignees are listed in the audit.

### Issues Discovered During Execution

- 147180f6 — Remaining removed-form test assertions and history comments are deleted (wave 5). Holistic review run 1 found removed-form assertions and history comments that the audit had not listed.

### Holistic Quality Notes

- Reviewers repeatedly failed three defects: tests duplicating a property owned elsewhere (`@/inv/orthogonal-tests`), comments restating code or narrating history (`@/inv/essential-code-prose`), and incomplete sweeps. Each was fixed by rework within two rounds.
- 147180f6 took six code-review rounds. Each round found further history comments or removed-artifact guards that the previous sweep missed. After the third failure the lead took over and ran an exhaustive comment triage plus a check for comments naming paths absent from the tree. The steward's brief reserves escalation for charter, criteria, and behaviour questions, so this was not escalated.
- Every Codex worker ran without cargo (sandbox limit). For those tasks, Rust verification came only from the cargo-ci gate.
- The installed `jit` binary is older than the merged code. Until `./scripts/install-jit.sh` runs, gates that call `jit validate` use the older, more lenient record-fidelity check.
