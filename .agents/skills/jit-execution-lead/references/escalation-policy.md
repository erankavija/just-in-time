# Escalation Policy

## The invoker

Escalations go to the invoker. A brief that names a parent lead makes that lead
the invoker: put the escalation under Needs decision in your return, or message
the lead when it is a peer session. Otherwise the invoker is the human: ask
them directly.

## Limits

| Setting | Value |
|---|---|
| MAX_REWORK_ATTEMPTS | 2 (3 attempts in total) |
| MAX_SAME_FINDING_REPEATS | 3 |

## Escalate

1. Creating an issue above the leaf tier.
2. A dependency on work in another container.
3. Any change to the container's or an issue's gates, criteria, or description,
   including a gate finding you judge wrong. Present the finding and your
   analysis.
4. Rework past `MAX_REWORK_ATTEMPTS`, or the same underlying defect found
   `MAX_SAME_FINDING_REPEATS` times. Present each attempt's findings and the
   current state; the options are guidance, takeover, or rejection.
5. A design choice with lasting consequences among several valid options: data
   model, public interface, integration pattern.
6. A blocker outside the container: infrastructure, access, work owned by
   others.
7. A change to shared infrastructure: CI, test framework, build tooling,
   project-wide configuration.

Everything else is yours: leaf issues inside the container, implementation
approach, document structure, rework, wave order, gates added to children,
priorities.

## Form

```
## Escalation: <kind>

**Container:** <title> (<short-id>)
**Issue:** <title> (<short-id>)

### Situation
<facts>

### Options
1. <option>: <trade-offs>

### Recommendation
<preference and reason, or none>

### Needed
<the decision or action that unblocks>
```
