# Session Handoff Template

Write a handoff when a session ends before the container is complete. Save it
as `handoff.md` in the container's artifact directory, then `handoff-2.md` and
so on; keep earlier handoffs.

```
# Handoff: <container title> (<short-id>), session <N>

**Date:** <ISO-8601>
**Prior handoffs:** <paths>

## Current state
Wave N of M, children by state, active claims, open escalations.

## What happened
One bullet per significant action and its result.

## Next
Ordered, actionable steps.

## Traps
Each: the approach that failed, the evidence, and what to do instead.

## Open questions for the invoker
Each: the question, its context, the options, a recommendation.

## References
Container, design and planning documents, result artifacts.
```

Fill Traps from the session: rejected approaches, misleading references, and
brief wording that sent a worker the wrong way. Link an unresolved trap from an
earlier handoff; remove a trap only when its cause is resolved.
