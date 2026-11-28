# crates/jit/src/domain/queries.rs — round 6 listing (cd65f98a)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

Audited queries.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-cd65f98a-domain-queries/crates/jit/src/domain/queries.rs`). The worktree diff changes only comments. All baseline evidence references remain, and neither revision has a protected derive in this file. `git diff --check` passed. Builds and tests were left to the lead as requested.

## Part A

Line numbers in the first column are from the file at dispatch. Homes use final line numbers. A line marked “sentence cut” retains its remaining text.

| Line | Text (first 80 chars) | Decision | Category or delete reason | Home |
|---:|---|---|---|---|
| 1 | //! This module provides domain-level query functions that operate on slices of | delete | orientation consolidated | queries.rs:1 |
| 2 | //! without requiring storage access. These are pure functions that can be used | delete | orientation consolidated | queries.rs:1 |
| 3 | //! independently of the CLI orchestration layer. | delete | orientation consolidated | queries.rs:1 |
| 14 | /// Optional restrictions on all issues; every supplied filter must match. | delete | duplicate | queries.rs:21 |
| 24 | /// Return issues admitted by every filter, preserving input order. | keep | contract | L21 |
| 48 | /// A listing hides archived issues unless explicitly included or selected by st | keep | contract | L45 |
| 57 | /// Optional restrictions on available work; label patterns are AND-combined. | delete | duplicate | queries.rs:830 |
| 64 | /// Return matching ready issues in priority order, preserving input order for t | keep | contract | L60 |
| 79 | /// The dependencies of `issue` that [`is_dependency_met`] rejects, resolved | keep | contract | L75 |
| 80 | /// against `resolved_issues`. | keep | contract | L76 |
| 81 | /// | delete | empty separator | restates |
| 82 | /// This is the population [`Issue::is_blocked`] answers over, so every surface | delete | duplicate | types.rs:93 |
| 83 | /// that explains a blocked issue names the same dependencies the predicate | delete | duplicate | types.rs:93 |
| 84 | /// counts. A dependency id that resolves to no issue blocks the issue too, but | keep | contract, sentence cut | L77 |
| 85 | /// carries no record to return; whole-repository validation reports such a | keep | contract | L78 |
| 86 | /// dangling id as its own defect. | keep | contract | L79 |
| 99 | /// Returns issues that are: | keep | contract | L92 |
| 100 | /// - In `Ready` state | keep | contract | L93 |
| 101 | /// - Unassigned | keep | contract | L94 |
| 102 | /// - Free of unmet dependencies (gates gate completion, not start) | keep | contract | L95 |
| 113 | /// Positions of a record set's issues by id and in id order: the one id and | keep | invariant | L106 |
| 114 | /// prefix resolution over a record set. Reads take the records it was built | keep | invariant | L107 |
| 115 | /// from and count as keyed lookups. | keep | invariant | L108 |
| 119 | /// Positions in id order, which is also normalised-id order, so an id | keep | invariant | L112 |
| 120 | /// prefix resolves by binary search. | keep | invariant | L113 |
| 148 | /// The records of `records` `prefix` names, in id order. | keep | contract | L141 |
| 169 | /// A parsed record set with its [`IdIndex`], read only through counted | keep | contract | L162 |
| 170 | /// lookups and passes. | keep | contract | L163 |
| 190 | /// The records `prefix` names, in id order. | delete | duplicate | queries.rs:141 |
| 195 | /// Every record, in parse order. | keep | contract | L187 |
| 202 | /// Issues keyed by id and by label, so a derivation over a few issues reads | keep | rationale | L194 |
| 203 | /// their neighbours and label holders without scanning the issue list. Over | keep | rationale | L195 |
| 204 | /// a capture, the session's [`DependencyGraph`] reverse index answers | keep | rationale | L196 |
| 205 | /// dependents; over another index's view, that view answers them. Records | keep | rationale | L197 |
| 206 | /// replaced or removed in this index shadow those beneath it through keyed | keep | rationale | L198 |
| 207 | /// lookups, so each read costs one lookup per layer. | keep | rationale | L199 |
| 208 | /// | keep | invariant | L200 |
| 209 | /// An id is in `replaced` or `removed`, never both; `added` and `added_ids` | keep | invariant | L201 |
| 210 | /// hold, once and in first-insertion order, every id inserted here that the | keep | invariant | L202 |
| 211 | /// base lacks, removed since or not, and reads skip those without a record. | keep | invariant | L203 |
| 218 | /// Reverse edges of the current replacements. | keep | invariant | L210 |
| 220 | /// Holders gained by replaced records' labels, which the base lacks. | keep | invariant | L212 |
| 233 | /// Captured positions by label `(namespace, value)`, built on first use. | keep | contract | L225 |
| 251 | /// An index whose changes layer over `base` and leave it untouched. | delete | duplicate | queries.rs:198 |
| 268 | /// Every issue: the base's in its order, then the added ones. | keep | contract | L259 |
| 290 | /// `id`'s record beneath this index's changes. | delete | restates | restates |
| 344 | /// Remove the record with `id`, which no read then returns. | delete | duplicate | queries.rs:198 |
| 354 | /// Current reverse edges, in unspecified order. | keep | contract | L343 |
| 371 | /// Consume the edited and inserted records still present in this layer. | keep | contract | L360 |
| 376 | /// Ids that have carried `namespace:value` (any value in `namespace` when | keep | contract | L365 |
| 377 | /// `value` is `None`) in some record: a superset, since | keep | contract | L366 |
| 378 | /// [`IssueView::labelled`] rechecks each current record. | keep | contract | L367 |
| 425 | /// Ids that some record `prefix` names has held: a superset, since | keep | contract | L414 |
| 426 | /// [`IssueView::resolve_prefix`] rechecks each current record. | keep | contract | L415 |
| 444 | /// A shared read handle on an [`IssueIndex`]. | delete | restates | restates |
| 455 | /// Every issue: the capture's in its order, then the added ones. | delete | duplicate | queries.rs:259 |
| 460 | /// The ids of the issues whose dependency list names `id`. | delete | duplicate | graph/mod.rs:573 |
| 466 | /// Dependencies in declaration order with missing records excluded. | delete | duplicate | graph/mod.rs:526 |
| 494 | /// A path longer than one edge from `source` to `target`, over present edges. | keep | contract | L479 |
| 508 | /// The issues `prefix` names, in id order. | delete | duplicate | queries.rs:141 |
| 519 | /// The issues `start` reaches along dependency edges in `direction`, each | keep | contract | L503 |
| 520 | /// once and without `start`; a reached issue `admits` rejects is dropped | keep | contract | L504 |
| 521 | /// and not walked through. | keep | contract | L505 |
| 553 | /// The issues carrying `namespace:value`, or any label in `namespace` when | keep | contract | L537 |
| 554 | /// `value` is `None`, in id order. | keep | contract | L538 |
| 576 | /// `issue`'s dependencies that resolve to an issue, keyed by id. | keep | contract | L560 |
| 586 | /// Repository reads on the current thread: keyed [`IssueIndex`] lookups, and | keep | contract | L570 |
| 587 | /// the records visited by passes over the repository, parsed issue records | keep | contract | L571 |
| 588 | /// included. | keep | contract | L572 |
| 644 | /// The issues [`derive_readiness_corrections`] re-derives. | delete | restates | restates |
| 647 | /// Issues a mutation can affect: new issues, issues whose dependency list | delete | duplicate | queries.rs:680 |
| 648 | /// changed, and direct dependents of an issue whose effective terminal state | delete | duplicate | queries.rs:681 |
| 649 | /// changed or which was removed. | delete | duplicate | queries.rs:682 |
| 651 | /// Every issue after the mutation. | delete | restates | restates |
| 655 | /// The readiness corrections the dependency graph demands of `after`, the | keep | contract | L635 |
| 656 | /// issues following a mutation of `before`, for the issues `scope` admits, | keep | contract | L636 |
| 657 | /// ordered by issue id. | keep | contract | L637 |
| 658 | /// | keep | rationale | L638 |
| 659 | /// A correction moves an issue only between `Backlog` and `Ready`, which meets | keep | rationale | L639 |
| 660 | /// no dependency and unmeets none, so one pass over `after` is complete. | keep | rationale | L640 |
| 696 | /// The readiness corrections `after` demands once each `(id, prior)` change | keep | contract | L676 |
| 697 | /// replaced `prior`, the record it held (`None` for a new issue), with | keep | contract | L677 |
| 698 | /// `after`'s record for `id` (none for a removed issue), ordered by issue id. | keep | contract | L678 |
| 699 | /// | keep | contract | L679 |
| 700 | /// Each change re-derives its issue when it is new or its dependency list | keep | contract | L680 |
| 701 | /// changed, and its direct dependents when its effective terminal state changed | keep | contract | L681 |
| 702 | /// or it was removed, so the work is bounded by the changes' neighbourhoods. | keep | contract | L682 |
| 746 | /// A typed reason explaining why an issue is blocked. | delete | restates | restates |
| 747 | /// | delete | empty separator | restates |
| 748 | /// Produced by [`query_blocked`]: the CLI matches on these variants to build it | keep | rationale | L726 |
| 749 | /// presentation form without re-parsing text. The [`Display`](std::fmt::Display | keep | rationale | L727 |
| 750 | /// implementation renders the human reason string (`dependency:<id> | keep | contract | L728 |
| 751 | /// (<title>:<state>)` and `gate:<key> (<status>)`) with wire tokens. | keep | contract | L729 |
| 754 | /// An unmet dependency: the issue waits on `id` (titled `title`), which is in | delete | duplicate | queries.rs:75 |
| 755 | /// `state`, a state that [`is_dependency_met`] rejects (anything short of an | delete | duplicate | types.rs:93 |
| 756 | /// effective terminal state — `Done`, `Rejected`, or `Archived` retired from | delete | duplicate | types.rs:95 |
| 757 | /// one of those). | delete | duplicate | types.rs:95 |
| 763 | /// A required gate that is not yet `Passed`. `status` is the gate's current | keep | contract, sentence cut | L737 |
| 764 | /// status, defaulting to [`GateStatus::Pending`] when it has never been | keep | contract | L738 |
| 765 | /// evaluated. | keep | contract | L739 |
| 785 | /// Query blocked issues with typed reasons for being blocked. | delete | restates | restates |
| 786 | /// | delete | empty separator | restates |
| 787 | /// Returns the issues [`Issue::is_blocked`] holds back, each with the list of | keep | contract | L759 |
| 788 | /// [`BlockingReason`]s explaining it: every unmet dependency (by | keep | contract | L760 |
| 789 | /// [`is_dependency_met`]) plus every required gate that has not passed. | keep | contract | L761 |
| 848 | /// Pattern format: `namespace:value` or `namespace:*` for wildcard matching. | delete | duplicate | labels.rs:204 |
| 859 | /// Query issues matching every given label pattern (AND-combined). | keep | contract | L830 |
| 860 | /// | delete | empty separator | restates |
| 861 | /// Each pattern uses the same `namespace:value` / `namespace:*` wildcard | delete | duplicate | labels.rs:204 |
| 862 | /// syntax as [`query_by_label`]; an issue is kept only when it matches every | delete | duplicate | queries.rs:830 |
| 863 | /// pattern in `patterns`. An empty `patterns` slice matches every issue. | keep | contract, sentence cut | L831 |
| 878 | /// Query strategic issues (those with strategic type labels). | keep | contract | L846 |
| 879 | /// | delete | empty separator | restates |
| 880 | /// Strategic types are defined in configuration (e.g., milestone, epic). | delete | duplicate | types.rs:2690 |
| 899 | /// Query closed issues (effectively terminal: `Done`, `Rejected`, or `Archived` | delete | duplicate | types.rs:59 |
| 900 | /// retired from one of those — [`Issue::is_effectively_terminal`]). | delete | duplicate | types.rs:63 |
| 909 | /// Count issues by state, enumerating **every** [`State`] variant. | delete | duplicate | queries.rs:873 |
| 910 | /// | delete | empty separator | restates |
| 911 | /// The result carries one `(state, count)` pair per variant in | keep | contract | L873 |
| 912 | /// [`State::ALL`] order, so a state with no issues is present with count `0` | keep | contract | L874 |
| 913 | /// (never omitted). This keeps the aggregation shape stable and complete | keep | rationale | L875 |
| 914 | /// regardless of which states happen to be populated, and derives the state | keep | rationale | L876 |
| 915 | /// list from the enum rather than hardcoding it (@/inv/domain-agnostic). | keep | evidence | L877 |
| 923 | /// Compute the bracket-scope membership for `jit validate --scope <container>`: | keep | contract | L885 |
| 924 | /// the container's transitive dependency closure, **including** any breakdown | keep | contract | L886 |
| 925 | /// boundary node `B` reached, but **bounded** so the walk does not descend | keep | contract | L887 |
| 926 | /// through `B` into its dependencies (`P` / upstream). The container id itself | keep | contract | L888 |
| 927 | /// always a member. | keep | contract | L889 |
| 928 | /// | keep | contract | L890 |
| 929 | /// The breakdown boundary type is supplied by the caller, not baked in: `B` is | keep | contract | L891 |
| 930 | /// the node carrying `type:<breakdown_type>`, where `breakdown_type` is the | keep | contract | L892 |
| 931 | /// caller's configured breakdown-node type (e.g. `"breakdown"`, or any custom | keep | contract | L893 |
| 932 | /// name) — derived by the caller from the applicable graph template's breakdown | keep | contract | L894 |
| 933 | /// node. The label string is built at runtime from that name, so the engine sta | keep | contract, sentence cut | L895 |
| 934 | /// domain-agnostic. | delete | duplicate | queries.rs:891 |
| 935 | /// | keep | contract | L896 |
| 936 | /// When `breakdown_type` is `None` — i.e. no applicable graph template, so the | keep | contract | L897 |
| 937 | /// container is not bracketed — there is no breakdown boundary: the walk is the | keep | contract | L898 |
| 938 | /// full transitive dependency closure of the container, with no halt. | keep | contract | L899 |
| 939 | /// | keep | contract | L900 |
| 940 | /// The container is matched by | keep | contract | L901 |
| 941 | /// its full id (the caller resolves partial ids before calling). A missing | keep | contract | L902 |
| 942 | /// container yields just that id. | keep | contract | L903 |
| 943 | /// | keep | contract | L904 |
| 944 | /// Membership here decides whose `when` rules are evaluated (D14); it is | keep | evidence | L905 |
| 945 | /// independent of `child-type-exclude`, which governs only the coverage rule's | keep | contract | L906 |
| 946 | /// candidate traversal. | keep | contract | L907 |
| 947 | /// | keep | doctest | L908 |
| 948 | /// # Examples | keep | doctest | L909 |
| 949 | /// | keep | doctest | L910 |
| 950 | /// \`\`\`rust | keep | doctest | L911 |
| 951 | /// use jit::domain::queries::bracket_scope_ids; | keep | doctest | L912 |
| 952 | /// use jit::domain::Issue; | keep | doctest | L913 |
| 953 | /// use jit::test_utils::issue_id; | keep | doctest | L914 |
| 954 | /// | keep | doctest | L915 |
| 955 | /// // A spine `C -> I -> B -> P`: container, an impl task, a breakdown node, | keep | doctest | L916 |
| 956 | /// // and the plan upstream of the breakdown. Edges point dependent -> dependen | keep | doctest | L917 |
| 957 | /// let mut c = Issue::draft(issue_id(1), "container".to_string(), String::new() | keep | doctest | L918 |
| 958 | /// c.labels = vec!["type:epic".to_string()]; | keep | doctest | L919 |
| 959 | /// c.dependencies = vec![issue_id(2)]; | keep | doctest | L920 |
| 960 | /// | keep | doctest | L921 |
| 961 | /// let mut i = Issue::draft(issue_id(2), "impl".to_string(), String::new()); | keep | doctest | L922 |
| 962 | /// i.dependencies = vec![issue_id(3)]; | keep | doctest | L923 |
| 963 | /// | keep | doctest | L924 |
| 964 | /// let mut b = Issue::draft(issue_id(3), "breakdown".to_string(), String::new() | keep | doctest | L925 |
| 965 | /// b.labels = vec!["type:breakdown".to_string()]; | keep | doctest | L926 |
| 966 | /// b.dependencies = vec![issue_id(4)]; | keep | doctest | L927 |
| 967 | /// | keep | doctest | L928 |
| 968 | /// let p = Issue::draft(issue_id(4), "plan".to_string(), String::new()); | keep | doctest | L929 |
| 969 | /// | keep | doctest | L930 |
| 970 | /// let issues = jit::domain::queries::IndexedIssues::new(vec![c, i, b, p]); | keep | doctest | L931 |
| 971 | /// let resolve = \|id: &_\| issues.get(id); | keep | doctest | L932 |
| 972 | /// | keep | doctest | L933 |
| 973 | /// // The walk halts AT the breakdown node: C, I and B are in scope, P is not. | keep | doctest | L934 |
| 974 | /// let ids = bracket_scope_ids(&issue_id(1), resolve, Some("breakdown")); | keep | doctest | L935 |
| 975 | /// assert!(ids.contains(&issue_id(1)) && ids.contains(&issue_id(2)) && ids.cont | keep | doctest | L936 |
| 976 | /// assert!(!ids.contains(&issue_id(4))); | keep | doctest | L937 |
| 977 | /// | keep | doctest | L938 |
| 978 | /// // With no configured boundary the walk descends the full closure. | keep | doctest | L939 |
| 979 | /// let full = bracket_scope_ids(&issue_id(1), resolve, None); | keep | doctest | L940 |
| 980 | /// assert!(full.contains(&issue_id(4))); | keep | doctest | L941 |
| 981 | /// \`\`\` | keep | doctest | L942 |
| 1318 | // Concatenating priority bands preserves input ties without repeating the sort. | keep | rationale | L1279 |
| 2078 | /// A repository whose stored readiness agrees with its acyclic graph: each | keep | rationale | L2039 |
| 2079 | /// issue depends only on lower-indexed issues. | keep | rationale | L2040 |
| 2119 | /// Apply one edit to `issues`, returning the edited set and the issues the | keep | contract | L2080 |
| 2120 | /// edit can reach: the edited source of an edge edit, or the direct | keep | contract | L2081 |
| 2121 | /// dependents of a changed or deleted issue. | keep | contract | L2082 |
| 2221 | // Each replaced id first takes a stale record, depending on every | delete | restates | restates |
| 2222 | // other issue and carrying another label, that its final record | delete | restates | restates |
| 2223 | // supersedes. | delete | restates | restates |

## Part B

Old lines are from `c99fc88ee`. This includes deletions found at dispatch and deletions made in this audit. A `restore` row records text that is back in the file.

| Old line | Text (first 80 chars) | Verdict |
|---:|---|---|
| 1 | //! Pure query operations on issue collections. | restore |
| 2 | //! | restates |
| 3 | //! This module provides domain-level query functions that operate on slices of | home queries.rs:1 |
| 4 | //! without requiring storage access. These are pure functions that can be used | home queries.rs:1 |
| 5 | //! independently of the CLI orchestration layer. | home queries.rs:1 |
| 17 | /// Optional restrictions on all issues; every supplied filter must match. | home queries.rs:21 |
| 60 | /// Optional restrictions on available work; label patterns are AND-combined. | home queries.rs:830 |
| 78 | /// Build a HashMap of issue ID to issue reference for dependency resolution. | restates |
| 79 | /// | restates |
| 80 | /// This is a common pattern used throughout query and validation code to enable | restates |
| 81 | /// efficient lookups when checking if issues are blocked by dependencies. | restates |
| 88 | /// | restates |
| 89 | /// This is the population [`Issue::is_blocked`] answers over, so every surface | home types.rs:93 |
| 90 | /// that explains a blocked issue names the same dependencies the predicate | home types.rs:93 |
| 91 | /// counts. A dependency id that resolves to no issue blocks the issue too, but | home queries.rs:77 |
| 106 | /// Query issues that are ready to be worked on. | restates |
| 107 | /// | restates |
| 152 | /// The record of `records` with `id`. | restates |
| 200 | /// The records `prefix` names, in id order. | home queries.rs:141 |
| 234 | /// The records an [`IssueIndex`] changes. | restates |
| 248 | /// `label` split as `(namespace, value)`. | restates |
| 263 | /// An index whose changes layer over `base` and leave it untouched. | home queries.rs:198 |
| 302 | /// `id`'s record beneath this index's changes. | restates |
| 310 | /// Insert `issue`, or replace the record with its id. | restates |
| 357 | /// Remove the record with `id`, which no read then returns. | home queries.rs:198 |
| 363 | /// This index as it stands. | restates |
| 458 | /// A shared read handle on an [`IssueIndex`]. | restates |
| 469 | /// Every issue: the capture's in its order, then the added ones. | home queries.rs:259 |
| 474 | /// The ids of the issues whose dependency list names `id`. | home graph/mod.rs:573 |
| 480 | /// Dependencies in declaration order with missing records excluded. | home graph/mod.rs:526 |
| 522 | /// The issues `prefix` names, in id order. | home queries.rs:141 |
| 629 | /// `run`'s result and the repository reads it made on this thread. | restore |
| 647 | /// Note a pass visiting `records` records of the repository. | restates |
| 660 | /// The issues [`derive_readiness_corrections`] re-derives. | restates |
| 663 | /// Issues a mutation can affect: new issues, issues whose dependency list | home queries.rs:680 |
| 664 | /// changed, and direct dependents of an issue whose effective terminal state | home queries.rs:681 |
| 665 | /// changed or which was removed. | home queries.rs:682 |
| 667 | /// Every issue after the mutation. | restates |
| 685 | /// [`derive_readiness_corrections`] over an indexed `after`. | restates |
| 763 | /// A typed reason explaining why an issue is blocked. | restates |
| 764 | /// | restates |
| 771 | /// An unmet dependency: the issue waits on `id` (titled `title`), which is in | home queries.rs:75 |
| 772 | /// `state`, a state that [`is_dependency_met`] rejects (anything short of an | home types.rs:93 |
| 773 | /// effective terminal state — `Done`, `Rejected`, or `Archived` retired from | home types.rs:95 |
| 774 | /// one of those). | home types.rs:95 |
| 776 | /// Id of the depended-on issue. | restates |
| 778 | /// Title of the depended-on issue. | restates |
| 780 | /// Current state of the depended-on issue. | restates |
| 783 | /// A required gate that is not yet `Passed`. `status` is the gate's current | home queries.rs:737 |
| 787 | /// The required gate key. | restates |
| 789 | /// Current gate status. | restates |
| 807 | /// Query blocked issues with typed reasons for being blocked. | restates |
| 808 | /// | restates |
| 819 | // Unmet dependencies, by the one predicate every surface shares. | home types.rs:93 |
| 828 | // Required gates that have not passed (absent status reads as Pending). | home queries.rs:738 |
| 848 | /// Query issues by assignee. | restates |
| 857 | /// Query issues by state. | restates |
| 866 | /// Query issues by priority. | restates |
| 875 | /// Query issues by label pattern. | restates |
| 876 | /// | restates |
| 877 | /// Pattern format: `namespace:value` or `namespace:*` for wildcard matching. | home labels.rs:204 |
| 889 | /// | restates |
| 890 | /// Each pattern uses the same `namespace:value` / `namespace:*` wildcard | home labels.rs:204 |
| 891 | /// syntax as [`query_by_label`]; an issue is kept only when it matches every | home queries.rs:830 |
| 892 | /// pattern in `patterns`. An empty `patterns` slice matches every issue. | home queries.rs:831 |
| 908 | /// | restates |
| 909 | /// Strategic types are defined in configuration (e.g., milestone, epic). | home types.rs:2690 |
| 910 | /// This function takes the list of strategic type names as a parameter. | restates |
| 929 | /// Query closed issues (effectively terminal: `Done`, `Rejected`, or `Archived` | home types.rs:59 |
| 930 | /// retired from one of those — [`Issue::is_effectively_terminal`]). | home types.rs:63 |
| 939 | /// Count issues by state, enumerating **every** [`State`] variant. | home queries.rs:873 |
| 940 | /// | restates |
| 963 | /// node. The label string is built at runtime from that name, so the engine sta | home queries.rs:891 |
| 964 | /// domain-agnostic. | home queries.rs:891 |
| 970 | /// This is a pure graph walk over dependency edges (no I/O), resolving each id | home queries.rs:1 |
| 971 | /// through `resolve`: a walk from the | restates |
| 972 | /// container that adds each dependency it reaches and continues descending, | home queries.rs:886 |
| 973 | /// except that (when a boundary type is configured) it never enqueues the | home queries.rs:887 |
| 974 | /// dependencies OF a boundary node — so `B` is collected as the boundary but | home queries.rs:888 |
| 975 | /// everything strictly upstream of it is excluded. The container is matched by | home queries.rs:901 |
| 1057 | /// [`bracket_scope_ids`] of `container` over `issues`. | restates |
| 1366 | // Create test issues | restates |
| 1373 | // Build the map | restates |
| 1376 | // Verify all issues are in the map | restates |
| 1382 | // Verify we can look up by ID | restates |
| 1434 | // Wildcard on one pattern, exact match on the other: AND still applies. | restates |
| 1475 | /// Build an issue with the given id, type label, and dependency ids. | restates |
| 1654 | // Display renders the canonical reason string. | restates |
| 1680 | // A Rejected dependency is met: only the in_progress one is a reason. | restates |
| 1712 | // A Backlog issue with an unmet dependency keeps it blocked; a required | restates |
| 1713 | // gate with no recorded status contributes a Pending gate reason. | restates |
| 1756 | // Container depends on an id absent from the store; the walk must not | restates |
| 1757 | // panic and must not include the missing id. | restates |
| 2269 | // Each replaced id first takes a stale record, depending on every | restates |
| 2270 | // other issue and carrying another label, that its final record | restates |
| 2271 | // supersedes. | restates |

## Edits

Deletion numbers refer to the dispatch file. Restoration numbers refer to the final file.

- Deleted L1
- Deleted L2
- Deleted L3
- Restored `//! Pure query operations on issue collections.` at L1
- Deleted L14
- Deleted L57
- Deleted L81
- Deleted L82
- Deleted L83
- Deleted the end of the duplicate sentence at L84. Its home is `types.rs:93`.
- Deleted L190
- Deleted L251
- Deleted L290
- Deleted L344
- Deleted L444
- Deleted L455
- Deleted L460
- Deleted L466
- Deleted L508
- Restored `` /// `run`'s result and the repository reads it made on this thread. `` at L599
- Deleted L644
- Deleted L647
- Deleted L648
- Deleted L649
- Deleted L651
- Deleted L746
- Deleted L747
- Deleted L754
- Deleted L755
- Deleted L756
- Deleted L757
- Deleted the first sentence at L763. Its home is `queries.rs:761`.
- Deleted L785
- Deleted L786
- Deleted L848
- Deleted L860
- Deleted L861
- Deleted L862
- Deleted the end of the duplicate sentence at L863. Its home is `queries.rs:830`.
- Deleted L879
- Deleted L880
- Deleted L899
- Deleted L900
- Deleted L909
- Deleted L910
- Deleted the start of the duplicate sentence at L933. Its home is `queries.rs:891`.
- Deleted L934
- Deleted L2221
- Deleted L2222
- Deleted L2223

`kept: 147, deleted: 44, restored: 2` — the kept count includes four lines with sentence cuts.

## Contract-loss screen (adversarial check e, read-only)

LOST: 0
