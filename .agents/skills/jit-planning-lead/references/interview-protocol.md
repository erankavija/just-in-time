# Interview Protocol

Extract the requester's intent before planning. Ask a human directly and an
agent requester by message, one question at a time.

1. **Read first.** Read every referenced artifact and the code it touches, so
   the questions are specific to them.
2. **Ask toward a testable definition of done:**
   - which outcomes count as success;
   - at what fidelity: exact within a tolerance, a trend, a ranking, or that it
     runs;
   - what is out of scope;
   - what the work must integrate with or leave intact.
3. **Scale the effort.** Small, well-understood work needs a short interview
   and no research. A new dependency, a choice among real alternatives, or an
   unfamiliar architecture earns investigation and research.
4. **Separate the decisions.** Pick reversible, low-stakes defaults yourself
   and note them. Ask the owner about the rest: how far a breaking change goes,
   which alternative to drop, where a responsibility belongs. Record each
   answer with the rejected options and reasons. When later evidence breaks a
   decision's premise, reopen it with the owner.
5. **Create the container once its shape is stable,** at the tier the owner
   sets.
6. **Converge to criteria.** Each confirmed outcome becomes one criterion in
   the form the content standards define. Author no plan before the owner has
   confirmed at least one `[hard]` criterion. Where intent stays unclear,
   record an assumption and confirm it, or escalate.

Running autonomously, derive intent from the artifacts and the existing
container, record every inference as an assumption, and stop when the
artifacts support no `[hard]` criterion.
