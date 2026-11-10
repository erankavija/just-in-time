# Mechanism and Instance in the Engine

How to classify a site in engine code under `@/inv/domain-agnostic`.

## The test

A site is **mechanism** when its assertion and its membership both derive from
what the repository declares, and it produces nothing when the repository
declares nothing. A site producing content the repository did not declare is an
**instance**. Mechanism belongs in the engine; an instance belongs in repository
configuration or a profile package.

A specific workflow (its gates, its templates, and the rules carrying its
sequencing opinion) reaches a repository as a profile package. A declaration
naming a particular gate, template, or node type is an instance.

## Mechanism vocabulary

Two classes of name stay in the engine:

- **A name a mechanism resolves through declared bindings**, default included.
  An unoverridden default names one parameter of a mechanism that runs
  regardless.
- **A rule over the repository's own registry.** It derives both its assertion
  and its membership from that registry and emits nothing for an empty one.
