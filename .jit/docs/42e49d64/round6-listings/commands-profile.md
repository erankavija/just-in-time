# crates/jit/src/commands/profile.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

Audited profile.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-commands-profile/crates/jit/src/commands/profile.rs`). The archive-routing explanation flagged by the issue is documented at `profile.rs:329`. The diff preserves every non-comment byte from the dispatched branch and every evidence pointer from `c99fc88ee`. No build or tests were run per dispatch.

## Part A

Line numbers refer to the edited file. Paragraph breaks and Rustdoc headings take the category of the prose they structure.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 70 | /// Parse one `--profile` value into the package directory it names, resolved | keep | contract | |
| 71 | /// later relative to the repository worktree. | keep | contract | |
| 114 | /// Location as the caller supplied it. | keep | contract | |
| 133 | /// The declaring package is | keep | rationale | |
| 134 | /// named because the adopter never asked for the dependency by name. | keep | rationale | |
| 149 | /// Profile application conflict detected before anything is published. | keep | contract | |
| 157 | /// Each differing path, relative to the checkout holding it. | keep | contract | |
| 160 | /// Final package and event overlay failed validation. | keep | contract | |
| 163 | /// Final overlay produced error-severity rule findings. | keep | contract | |
| 168 | /// Conflicting repository-relative package target. | keep | contract | |
| 177 | /// Repository-relative destination the add would have published at. | keep | contract | |
| 182 | /// Read-only command options for the package's non-secret input channels. | keep | contract | |
| 185 | /// Optional TOML file containing exactly one `[variables]` string table. | keep | contract | |
| 187 | /// Repeated typed assignments in command-line occurrence order. | keep | contract | |
| 197 | /// Capture the variable inputs `options` names for the closure `packages` | keep | contract | |
| 198 | /// forms, validated once against that closure's declarations. | keep | contract | |
| 247 | /// One profile selection, built once per invocation by | keep | invariant | |
| 248 | /// [`ProfileOps::select_profiles`]. | keep | invariant | |
| 257 | /// The selected packages, one per selector occurrence, in occurrence order. | keep | contract | |
| 262 | /// The selected packages' dependency closure, dependency first. | keep | contract | |
| 303 | /// A repeated selector reads its package once. | keep | invariant | |
| 325 | /// No resolved variable value and | keep | contract | |
| 326 | /// nothing outside the package or its declared repository authorities | keep | contract | |
| 327 | /// reaches the archive. | keep | contract | |
| 328 | /// | keep | contract | |
| 329 | /// The output path is the caller's, and it is published no-replace through | keep | contract | |
| 330 | /// the repository export classification — into the repository | keep | contract | |
| 331 | /// through one redo record when it lands inside a repository | keep | contract | |
| 332 | /// root, and through the shared external publisher when it does not. | keep | contract | |
| 333 | /// | keep | contract | |
| 334 | /// # Errors | keep | contract | |
| 335 | /// | keep | contract | |
| 336 | /// A package directory that is not worktree content or does not read as a | keep | contract | |
| 337 | /// package; an archive that cannot be built; and an occupied or | keep | contract | |
| 338 | /// unpublishable output path. | keep | contract | |
| 348 | /// Rehearse packing a package without writing the archive. | keep | contract | |
| 404 | /// The archive is read as hostile input: its bytes are bounded before they | keep | contract | |
| 405 | /// are held, every entry is validated as a safe relative path of an | keep | contract | |
| 406 | /// admissible kind, the extracted content is validated as a package, and | keep | contract | |
| 407 | /// its identity is recomputed and held against the digest the archive | keep | contract | |
| 408 | /// carries. Nothing is written until all of that has passed, so a refused | keep | contract | |
| 409 | /// or interrupted add leaves no partially extracted package behind. | keep | contract | |
| 410 | /// | keep | contract | |
| 411 | /// # Errors | keep | contract | |
| 412 | /// | keep | contract | |
| 413 | /// Every [`crate::profile::PackageArchiveError`] the read reports; an archive that cannot | keep | contract | |
| 414 | /// be read or is larger than a package archive may be; a destination that | keep | contract | |
| 415 | /// is not worktree content or is occupied; and the publication failures of | keep | contract | |
| 416 | /// the shared mutation session. | keep | contract | |
| 426 | /// Rehearse adding an archive without publishing its package tree. | keep | contract | |
| 544 | // What occupies the output path is read to decide | keep | contract | |
| 545 | // it is occupied, and an occupant larger than a package archive | keep | contract | |
| 546 | // may be exhausts the byte budget: that is a refusal carrying a | keep | contract | |
| 547 | // less specific message than the occupied-path one, never a | keep | contract | |
| 548 | // publication. | keep | contract | |
| 549 | // | keep | rationale | |
| 550 | // `max_depth` therefore bounds only how deep an operator may | keep | rationale | |
| 551 | // name `--output`, and no package's own paths reach it: the | keep | rationale | |
| 552 | // archive is one file, wherever the operator puts it. | keep | rationale | |
| 613 | /// # Errors | keep | contract | |
| 614 | /// | keep | contract | |
| 615 | /// An unreadable selector, an unsatisfiable dependency graph, an | keep | contract | |
| 616 | /// unreadable values file, a variable input the closure does not declare, | keep | contract | |
| 617 | /// and a package that cannot be resolved or composed. | keep | contract | |
| 684 | /// Rehearse applying `selection`: a read-only run that fails exactly where | keep | contract | |
| 685 | /// the application would, final validation included. | keep | contract | |
| 700 | /// A package that is not installed is reported as readily as one that is, | keep | contract | |
| 701 | /// so an adopter inspects a package before applying it. | keep | contract | |
| 702 | /// | keep | contract | |
| 703 | /// # Errors | keep | contract | |
| 704 | /// | keep | contract | |
| 705 | /// A repository that cannot be read. | keep | contract | |
| 713 | /// Derive `selection`'s dependency-first unique closure from one capture: | keep | invariant | |
| 714 | /// a publication's through one mutation session and one `session.apply` | keep | invariant | |
| 715 | /// call at most, a preview's through the read driver. | keep | invariant | |
| 738 | // A plan its decisions already refuse never reaches final validation | keep | rationale | |
| 739 | // in the publication this reports on, and its overlay omits what | keep | rationale | |
| 740 | // they refuse. | keep | rationale | |
| 783 | /// Only the selection's own closure is a candidate: a package this | keep | contract | |
| 784 | /// repository applied earlier takes no part unless the selection reaches it. | keep | contract | |
| 807 | /// Extend `packages` with the dependency closure of `roots` in canonical | keep | contract | |
| 808 | /// id order; the first unresolvable dependency ends the walk. | keep | contract | |
| 850 | /// A package read from a directory states where its dependencies are by | keep | contract | |
| 851 | /// where it sits: the dependency is looked for beside it, in a directory | keep | contract | |
| 852 | /// named by the dependency's own id. A directory that is not there, or that | keep | contract | |
| 853 | /// holds a package declaring another profile, is not that dependency, so | keep | contract | |
| 854 | /// the dependency is not found. A directory that is there and cannot be | keep | contract | |
| 855 | /// read as a package is reported rather than passed over, because its | keep | contract | |
| 856 | /// failure is the actionable answer. | keep | rationale | |
| 929 | // A package that re-derives the default rules reaches the schemas they | keep | rationale | |
| 930 | // reference, and reaching a schema that is absent means proving its | keep | rationale | |
| 931 | // absence against the directory listing, so the directory is discovered | keep | rationale | |
| 932 | // whether or not the package names a target under it. | keep | rationale | |
| 1046 | /// Refuse `plan` when a path its delta writes differs from `HEAD`. | keep | contract | |
| 1047 | /// | keep | contract | |
| 1048 | /// A path outside the detected checkout proceeds. | keep | contract | |
| 1062 | // Git reports paths from its physical top level. | keep | rationale | |
| 1102 | /// Insert one package image without allowing selector or dependency traversal | keep | invariant | |
| 1103 | /// order to choose between different images for one semantic profile id. | keep | invariant | |
| 1129 | // A stable choice between byte-identical copies; package bytes and graph | keep | rationale | |
| 1130 | // claims remain the semantic identity. | keep | rationale | |
| 1140 | /// A publication writes only over absent paths, so this bounds what an occupied | keep | rationale | |
| 1141 | /// destination holds at the tree's paths: past it, an add is refused for the | keep | contract | |
| 1142 | /// budget rather than for the occupant. | keep | contract | |
| 1145 | /// Each bound derives from what the package model constrains: the model bounds | keep | rationale | |
| 1146 | /// a package's file count and total size and leaves its paths' depth and length | keep | rationale | |
| 1147 | /// free, so a bound assuming a path shape would refuse an archive `jit profile | keep | rationale | |
| 1148 | /// pack` writes. The manifest names every file besides itself and no source | keep | rationale | |
| 1149 | /// twice, so the declared path lengths sum below the package byte budget. That | keep | rationale | |
| 1150 | /// bounds the directories the tree can need ([`CaptureBudget::max_listings`]) | keep | rationale | |
| 1151 | /// and the components of any one path ([`CaptureBudget::max_depth`]). | keep | rationale | |
| 1166 | /// Resolve and classify a selector before a cached package can satisfy it. | keep | invariant | |
| 1248 | /// The archive is external input an adopter obtained over a channel they chose, | keep | contract | |
| 1249 | /// so the path is the caller's to name and is resolved against the invocation | keep | contract | |
| 1250 | /// directory like any other path argument; the worktree boundary that governs | keep | contract | |
| 1251 | /// where a package may be *published* says nothing about where an archive may | keep | contract | |
| 1252 | /// be read from. | keep | contract | |
| 1253 | /// | keep | contract | |
| 1254 | /// The read stops one byte past what a package archive may occupy, so an | keep | rationale | |
| 1255 | /// enormous file is refused rather than held. | keep | rationale | |
| 1283 | /// The location is taken from the directory the package recorded while reading | keep | contract | |
| 1284 | /// itself, never from a path supplied beside it. A directory that resolves | keep | contract | |
| 1285 | /// outside the worktree is refused, because a report names a package by a | keep | rationale | |
| 1286 | /// location that does not depend on machine state. | keep | rationale | |
| 1415 | /// The asset | keep | rationale | |
| 1416 | /// target follows the id so two authored packages publish different files | keep | rationale | |
| 1417 | /// and their applications are distinguishable. | keep | rationale | |
| 1569 | /// Every package this repository authors publishes targets of its own, so | keep | rationale | |
| 1570 | /// two packages claiming one target — which is what a conflict between | keep | rationale | |
| 1571 | /// packages is — are authored from the same fixture tree the other | keep | rationale | |
| 1572 | /// scenarios read (`@/invariant/shared-test-contracts`). | keep | evidence | |
| 1618 | /// A lifecycle scenario turns on exactly what a manifest declares — its | keep | rationale | |
| 1619 | /// version, its variables, which assets a variable reaches — and a package | keep | rationale | |
| 1620 | /// admits no file its manifest does not declare, so these cases author the | keep | rationale | |
| 1621 | /// whole tree they mean instead of staging a fixture whose own asset the | keep | rationale | |
| 1622 | /// authored manifest would have to keep declaring. The one builder is | keep | rationale | |
| 1623 | /// shared by every case below (`@/invariant/shared-test-contracts`). | keep | evidence | |
| 1661 | /// A rehearsal writes nothing, which is a statement about the whole | keep | rationale | |
| 1662 | /// repository rather than about the targets a plan happens to name. The | keep | rationale | |
| 1663 | /// coordination locks a held session creates are machine-local rather than | keep | rationale | |
| 1664 | /// repository content, so holding a session is not a write. | keep | rationale | |
| 1734 | /// A selection is refused as a whole and carries every target that refused | keep | rationale | |
| 1735 | /// it, so a test reads that set rather than the variant that carried it | keep | rationale | |
| 1736 | /// (`@/invariant/semantic-test-assertions`). | keep | evidence | |
| 2138 | /// A configuration declaring only the project, whose name both routes of a | keep | rationale | |
| 2139 | /// composition share, so what an application writes afterwards is what the | keep | rationale | |
| 2140 | /// applied packages declare and the repositories differ only in that. | keep | rationale | |
| 2143 | /// The configuration a repository carries, parsed rather than read as | keep | rationale | |
| 2144 | /// bytes: key order and formatting are not what a comparison is about. | keep | rationale | |
| 2168 | /// The repository-relative file a project-scope item-kind declaration reads | keep | contract | |
| 2169 | /// its items from, or `None` for a kind that needs no source. | keep | contract | |
| 2434 | // The routes share | keep | rationale | |
| 2435 | // nothing, so they run concurrently, and publish unsynced: the property | keep | rationale | |
| 2436 | // is the composition, not crash durability. | keep | rationale | |
| 3616 | // jit:96268a98 — `jit profile diff` states what a selection would change | keep | evidence | |
| 3617 | // before anything is published. | keep | evidence | |

## Part B

`profile.rs` refers to the audited file. Other homes are relative to `crates/jit/src/`. Lines 414 and 497 had already been deleted on dispatch and were restored at their original items.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 31 | /// Project one run's dependency-first per-package answers onto the ordered root | home profile/application.rs:119 |
| 32 | /// observations the caller made. | home profile/application.rs:121 |
| 33 | /// | home profile/application.rs:120 |
| 34 | /// A closure member the caller did not name is reported once, before the roots. | home profile/application.rs:121 |
| 35 | /// A repeated root selector observes the publication its first occurrence | home profile/application.rs:88 |
| 36 | /// accounts for ([`ProfileApplyResult::observed_again`]). | home profile/application.rs:88 |
| 70 | /// A malformed `--profile` selector. | restates |
| 73 | /// The selector names no directory. | restates |
| 88 | /// Parse the ordered `--profile` selector stream of a profile command. | home profile.rs:257 |
| 99 | /// Parse the ordered `--set NAME=VALUE` assignments of a profile command. | home profile.rs:187 |
| 118 | /// A profile no package location supplies. | restates |
| 122 | /// The profile that was looked for. | restates |
| 126 | /// Failure resolving which package bytes a command reads. | restates |
| 127 | /// | restates |
| 128 | /// Resolution names the route a selector addressed together with what failed. | restates |
| 131 | /// A supplied location holds no readable package. | restates |
| 134 | /// Location as the caller supplied it. | restore |
| 136 | /// Package-reader failure. | restates |
| 139 | /// A supplied archive could not be opened or read. | restates |
| 142 | /// Location as the caller supplied it. | home profile.rs:114 |
| 144 | /// Archive-reader failure. | restates |
| 148 | /// A package whose live sources are drawn from repository content could | home profile/package_capture.rs:131 |
| 149 | /// not be assembled for an archive. | restates |
| 152 | /// Location as the caller supplied it. | home profile.rs:114 |
| 154 | /// Capture failure. | restates |
| 157 | /// A declared dependency could not be loaded. The declaring package is | home profile.rs:133 |
| 164 | /// Package whose manifest declares the dependency. | restates |
| 166 | /// Dependency that manifest names. | restates |
| 168 | /// Why loading it failed. | restates |
| 173 | /// How an adopter clears [`ProfileApplyError::UncommittedTargets`]. | restates |
| 180 | /// Paths the publication would write differ from `HEAD`. | home profile.rs:1046 |
| 195 | /// Number of blocking findings. | restates |
| 198 | /// Package targets overlap application-owned audit or scratch state. | home repository_state/path.rs:302 |
| 204 | /// A package's bytes were read from outside the repository worktree. | restates |
| 207 | /// Resolved package directory the bytes were read from. | home profile.rs:1283 |
| 210 | /// An archived package's destination already holds something. | restates |
| 219 | /// | restates |
| 220 | /// The command boundary turns these filesystem and process inputs into the | restates |
| 221 | /// pure [`VariableInputs`] value consumed by profile resolution. | restates |
| 288 | /// | home profile.rs:247 |
| 289 | /// Building it reads the packages the selectors name, resolves their | restates |
| 290 | /// dependency graph through [`ResolvedProfileGraph::resolve`], validates the | restates |
| 291 | /// variable inputs against the closure's declarations, and resolves and | home profile.rs:197 |
| 292 | /// composes every closure member. Plan, apply, diff and initialization take | restates |
| 293 | /// this value, so an invocation runs each of those stages once. | home profile.rs:247 |
| 312 | /// Every member's composition input, in closure order. | restates |
| 320 | /// The semantic contributions of every member, which each input composes | home repository_state/profile_apply.rs:694 |
| 321 | /// its shared identities against. | home repository_state/profile_apply.rs:696 |
| 327 | /// One member of a [`ProfileSelection`]'s closure. | restates |
| 336 | /// The package as it was read. | restates |
| 342 | /// Profile-package and repository-initialization operations of a [`CommandExecu | restates |
| 348 | /// The profile-package and repository-initialization family. | restates |
| 355 | /// Resolve every selector in occurrence order before any package is applied. | home profile.rs:257 |
| 356 | /// | restates |
| 379 | /// Pack the package at `package_source` into one portable archive at | restates |
| 380 | /// `output`. | restates |
| 381 | /// | restates |
| 382 | /// The package directory is a worktree path resolved the way every other | home profile.rs:336 |
| 383 | /// path argument is. The package is captured before it is archived, so live | home repository_state/export.rs:90 |
| 384 | /// assets are drawn from their declared repository targets. A symbolic link, an | home profile/package_capture.rs:131 |
| 385 | /// entry of another kind, or content the manifest does not declare is | home profile/package_capture.rs:145 |
| 386 | /// refused before an archive exists. No resolved variable value and | home profile.rs:325 |
| 393 | /// root, and through the shared external publisher when it does not. An | home profile.rs:332 |
| 394 | /// occupied output path is refused either way. | home profile.rs:337 |
| 395 | /// | home profile/package_archive.rs:247 |
| 396 | /// The archive carries the package's identity digest so an add can verify | home profile/package_archive.rs:242 |
| 397 | /// it. That is integrity: it detects a truncated or corrupted archive, and | home profile/package_archive.rs:248 |
| 398 | /// says nothing about who produced one. | home profile/package_archive.rs:251 |
| 414 | /// Rehearse packing a package without writing the archive. | restore |
| 470 | /// Place the package one archive carries at `destination`. | restates |
| 471 | /// | restates |
| 479 | /// The destination is a worktree path and must be absent: an add publishes a pa | home profile.rs:415 |
| 480 | /// outside, never over one already there. | home profile.rs:415 |
| 481 | /// | home profile.rs:410 |
| 497 | /// Rehearse adding an archive without publishing its package tree. | restore |
| 536 | /// Publish one validated package tree at `destination`, answering every path | restates |
| 537 | /// it creates. | restates |
| 538 | /// | restates |
| 539 | /// The destination must be absent, which is enforced against the same | home repository_state/package_tree.rs:128 |
| 540 | /// captured image the plan is derived from. One that becomes occupied | home repository_state/package_tree.rs:128 |
| 541 | /// afterwards is refused at apply, because the plan creates it with an absent | home repository_state/image.rs:1195 |
| 542 | /// preimage. Unless `publish`, the plan is derived through the read driver | home repository_state/image.rs:1199 |
| 543 | /// and only answered. | home profile.rs:426 |
| 612 | /// Publish one built archive at the output path the caller named. | restates |
| 613 | /// | restates |
| 614 | /// The destination is classified by `classify_repository_export`, so an | home profile.rs:329 |
| 615 | /// archive written inside a repository root goes through the mutation | home profile.rs:331 |
| 616 | /// session's redo record and one written outside goes through the shared extern | home profile.rs:332 |
| 617 | /// publisher. Both refuse an occupied path. | home profile.rs:337 |
| 629 | // The export reads exactly two paths — the output path and its | home repository_state/export.rs:53 |
| 630 | // parent — plus that parent's listing, whatever the path's | home repository_state/export.rs:53 |
| 631 | // depth: it enumerates no ancestors, so nothing here scales | home repository_state/export.rs:53 |
| 632 | // with depth. What occupies the output path is read to decide | home profile.rs:544 |
| 659 | // Staging is not publication: the archive lands in a temporary | home storage/external_publish.rs:56 |
| 660 | // file outside both repository roots so the shared no-replace | restates |
| 661 | // publisher can rename it into place, and nothing at the output | home storage/external_publish.rs:124 |
| 662 | // path is touched until that publisher commits. | home storage/external_publish.rs:124 |
| 678 | /// Inspect every selected profile package in selector occurrence order. | home profile/application.rs:165 |
| 689 | /// Build one package inspection entry after selector-level ambiguity checks | restates |
| 690 | /// have already run for the complete request. | restates |
| 708 | /// Build the selection one invocation acts on. | home profile.rs:247 |
| 709 | /// | home profile.rs:247 |
| 790 | /// Apply `selection`'s complete closure through one held session. | home profile.rs:713 |
| 791 | /// | home profile.rs:713 |
| 792 | /// Selector occurrence order remains a result concern only. | home repository_state/mod.rs:785 |
| 800 | /// Report what applying a selection would do to this repository, conflicts | home profile/application.rs:37 |
| 801 | /// included, without publishing any of it. | home profile/application.rs:37 |
| 802 | /// | home profile/application.rs:37 |
| 804 | /// so an adopter inspects a package before applying it. The report derives | home profile.rs:701 |
| 805 | /// from the capture the publication would, admitted as one repository | home profile.rs:713 |
| 806 | /// version. | home commands/mod.rs:564 |
| 888 | /// Resolve the selected packages' dependency closure, then settle every | home profile/graph.rs:47 |
| 889 | /// dependency, incompatibility, and engine range claim before a caller | home profile/graph.rs:49 |
| 890 | /// prepares a publication. | home profile/graph.rs:49 |
| 891 | /// | home profile/graph.rs:48 |
| 959 | /// Resolve a dependency from a sibling package. | home profile.rs:850 |
| 960 | /// | home profile.rs:850 |
| 994 | /// Capture and close the complete selection once. A retry restarts from a | home profile.rs:713 |
| 995 | /// fresh session image; no member of the selection is published until | home commands/mod.rs:490 |
| 996 | /// the final aggregate plan reaches `session.apply`. | home profile.rs:714 |
| 997 | /// | home profile.rs:713 |
| 998 | /// `mode` decides what a decision that cannot be published does here. A | home profile/application.rs:27 |
| 999 | /// publication and its rehearsal refuse it, final validation included, and | home profile.rs:684 |
| 1000 | /// the difference report alone carries it through. | home profile/application.rs:37 |
| 1136 | /// Why final validation refuses the repository `plan` would publish, if it does | restates |
| 1259 | /// How many package-model byte budgets one package-tree capture may read. | restates |
| 1260 | /// | restates |
| 1266 | /// Bounds for publishing one package tree at `destination`. | restates |
| 1267 | /// | restates |
| 1276 | // Saturating throughout: a bound that wrapped would be smaller than the | restates |
| 1277 | // model demands. | restates |
| 1318 | /// Read the package at a location the caller supplied. | restates |
| 1323 | /// Reuse the repository layout's canonical root classification before reading a | home profile.rs:1166 |
| 1324 | /// package directory. This is deliberately the same worktree/data-root | home repository_state/path.rs:614 |
| 1325 | /// boundary used for every persisted package origin. | home profile.rs:1284 |
| 1357 | /// Resolve one caller-supplied package directory to worktree content. | restates |
| 1358 | /// | restates |
| 1359 | /// A package directory is repository material an adopter reads and commits, so | home repository_state/package_tree.rs:67 |
| 1360 | /// the separate data root and anything outside the repository are refused — | home repository_state/package_tree.rs:68 |
| 1361 | /// the same rule [`package_origin`] applies to the directory a package's bytes | home profile.rs:1283 |
| 1362 | /// were read from, applied here to a directory the caller only named. | home profile.rs:336 |
| 1363 | /// Resolution goes through the shared export classifier, so a relative path | home repository_state/export.rs:88 |
| 1364 | /// means what the invoking shell means by it. | home repository_state/export.rs:90 |
| 1385 | /// Read one archive the caller named, bounded before its bytes are held. | home profile.rs:1254 |
| 1386 | /// | home profile.rs:1253 |
| 1391 | /// be read from. Nothing else is opened: no directory is searched for it, and | home profile.rs:1252 |
| 1392 | /// no other location is consulted when it is absent. | restates |
| 1423 | /// The worktree-relative origin a package's own bytes came through. | home profile/application.rs:60 |
| 1424 | /// | home profile/application.rs:60 |
| 1428 | /// location that does not depend on machine state. The selected data root is | home profile.rs:1286 |
| 1429 | /// not a worktree location even when it nests inside one, so a package placed | home repository_state/export.rs:90 |
| 1430 | /// under it is refused by the same rule. | home profile.rs:1285 |
| 1451 | /// One member's answer to a run, from the decision `plan` carries. | restates |
| 1467 | /// Convert resolved package content into neutral claims. | restates |
| 1524 | /// Fail one named session moment, then let the next mutation session run. | restates |
| 1548 | /// The checked-in fixture tree every case below stages a copy of. | restates |
| 1553 | /// Worktree-relative location the cases stage the fixture package at. | restates |
| 1554 | /// | restates |
| 1555 | /// A package is applied from inside the repository it is applied to, | home profile.rs:1284 |
| 1556 | /// because application refuses a package outside the worktree. | home profile.rs:1285 |
| 1559 | /// The fixture package, written into the repository at `relative` and read | restates |
| 1560 | /// back from there. | restates |
| 1569 | /// The fixture package tree written at `relative`, rewritten to declare | restates |
| 1570 | /// `id`, an asset target of its own, and a dependency on each of | restates |
| 1571 | /// `dependencies`, and read back from there. | restates |
| 1572 | /// | restates |
| 1573 | /// No package this repository ships declares a dependency, so a composition | history |
| 1574 | /// scenario is authored here rather than borrowed from one. The asset | home profile.rs:1415 |
| 1591 | /// A v2 package with explicit dependency, incompatibility, and engine | restates |
| 1592 | /// range declarations for graph-resolution tests. | restates |
| 1636 | /// Apply `selectors` the way `jit profile apply` does. | restates |
| 1648 | /// Resolve `selector` to the one package it names. | restates |
| 1659 | /// The canonical plan `package`'s closure prepares in `session`, and what | restates |
| 1660 | /// `package` decides in it. | restates |
| 1690 | /// Rehearse `selectors` the way `jit profile apply --dry-run` does. | restates |
| 1702 | /// Report `selectors` the way `jit profile diff` does. | restates |
| 1714 | /// Select a package through the worktree location it was read from. | restates |
| 1722 | /// The profile ids this repository's audit log records as applied, in the | restates |
| 1723 | /// order it recorded them. | restates |
| 1739 | /// The fixture package tree written at `relative`, rewritten to declare | restates |
| 1740 | /// `id`, to publish `content` at asset target `target`, and to carry | restates |
| 1741 | /// `contributions` verbatim, and read back from there. | restates |
| 1742 | /// | restates |
| 1782 | /// A package declaring `id` and publishing `content` at asset target | restates |
| 1783 | /// `target`. | restates |
| 1794 | /// A package tree at `relative` holding `manifest` and exactly the named | restates |
| 1795 | /// `sources`, read back from there. | restates |
| 1796 | /// | restates |
| 1825 | /// Command options carrying repeated `--set NAME=VALUE` assignments. | restates |
| 1841 | /// Every file this repository holds, keyed by its path below the worktree. | restates |
| 1842 | /// | restates |
| 1868 | /// A package declaring `id`, publishing an asset target of its own, and | restates |
| 1869 | /// contributing the label namespace `namespace` described as `description`. | restates |
| 1910 | /// A manifest fragment declaring the label namespace `namespace` as | restates |
| 1911 | /// `description`. | restates |
| 1920 | /// Every target `error` refused, in the order the plan decided them. | home repository_state/profile_apply.rs:579 |
| 1921 | /// | restates |
| 1932 | /// The repository target one refused decision names. | restates |
| 2007 | // The workflow package and the package it depends on, side by side | restates |
| 2008 | // inside the worktree, which is where a declared dependency is | home profile.rs:850 |
| 2009 | // looked for. | home profile.rs:851 |
| 2246 | // The reported location resolves, from the worktree root alone, back to | home profile/application.rs:60 |
| 2247 | // the directory whose bytes were applied. | home profile.rs:1283 |
| 2259 | // Two directories inside the worktree hold byte-identical packages. | restates |
| 2260 | // Nothing but the directory a package was read through distinguishes | restates |
| 2261 | // them, so the reported location must follow that and only that. | home profile.rs:1283 |
| 2311 | // The selected data root is not a worktree location, so a package | home repository_state/path.rs:614 |
| 2312 | // placed under it has no worktree-relative location to report. | home profile.rs:1285 |
| 2332 | /// This repository's `id` package, assembled from its checkout into | restates |
| 2333 | /// `worktree`, which is where a package has to sit to be applied to the | home profile.rs:1284 |
| 2334 | /// repository rooted there. | home profile.rs:1285 |
| 2352 | /// The map identities a package declares, each with the configuration | restates |
| 2353 | /// table it declares it in and the value it declares, in manifest order. | restates |
| 2382 | /// The item-kind declarations one package contributes, by kind name. | restates |
| 2399 | // The address is over content: re-reading the same declarations | restates |
| 2400 | // reproduces it, and the workflow package next to it does not share it. | restates |
| 2404 | // One repository target, because every declaration writes the | restates |
| 2405 | // configuration registry and the package publishes no file. | restates |
| 2417 | // The manifest is the whole package: no file is published with it, so | restates |
| 2418 | // no gate prompt, checker, or template body arrives either. | restates |
| 2422 | // Gates, rules, and templates are the registries a sequencing opinion | restates |
| 2423 | // reaches a repository through; every declaration here writes the | restates |
| 2424 | // configuration registry instead. | restates |
| 2448 | // The package publishes no file at all, so every source it names is | restates |
| 2449 | // one initialization already wrote. | restates |
| 2464 | // Nothing is left out: every registry initialization writes and can hold | restates |
| 2465 | // addressable items is claimed by one of these kinds. | restates |
| 2487 | // The package writes the configuration, so applying it re-derives the | home repository_state/profile_apply.rs:723 |
| 2488 | // default rules and the schemas they reference — targets it names none | home repository_state/profile_apply.rs:726 |
| 2489 | // of, and whose drift it therefore has to reach without being told. | home repository_state/profile_apply.rs:727 |
| 2506 | // The projection the repository already had is restored, and the | restates |
| 2507 | // registry the package declared brings its own along, though the | restates |
| 2508 | // package names neither as a target. | restates |
| 2515 | // An initialization writes the structural minimum, so what the applied | restates |
| 2516 | // package declares is the whole of the repository's vocabulary. Each | restates |
| 2517 | // assertion below reads the manifest rather than a copy of its values, | restates |
| 2518 | // so the repository is compared against the package's own declaration. | restates |
| 2552 | // Every declaration the manifest carries reaches the table it targets, | restates |
| 2553 | // under the identity and value the manifest gave it. | restates |
| 2629 | // A type name, a namespace and an item kind are each a map identity in | restates |
| 2630 | // one of these tables, so what the two packages declare in them is what | restates |
| 2631 | // they may not both declare. | restates |
| 2667 | // Two bare repositories, one per route: the explicit one has both | restates |
| 2668 | // packages applied to it in turn, and the resolved one names only the | restates |
| 2669 | // workflow package and receives the default as its declared | restates |
| 2670 | // dependency. They start identical, so the configurations they end with | home profile.rs:2138 |
| 2671 | // may differ only by the route that reached them. The routes share | home profile.rs:2434 |
| 2706 | // A contribution restating an identity under another value is refused | home repository_state/profile_apply.rs:799 |
| 2707 | // as a conflict, so an application that answers at all reported none. | home profile/difference.rs:136 |
| 2730 | // The two routes reach the composition differently. The explicit one | restates |
| 2731 | // applies the dependency in its own right, so the workflow package's | restates |
| 2732 | // own closure then finds it already applied; the resolved one applies | restates |
| 2733 | // both under the single application of the package naming the other. | restates |
| 2768 | // Not two repositories agreeing on nothing: every identity either | restates |
| 2769 | // package declares reached the configuration the comparison is over, | restates |
| 2770 | // carrying the value that package declares for it. | restates |
| 2803 | // The claim timing defaults are engine constants. A package projects | home runtime_defaults.rs:3 |
| 2804 | // nothing, so its guidance points at the reference that projects them. | home runtime_defaults.rs:14 |
| 3111 | // The set is the answer, in the order it was applied: the dependency, | restates |
| 3112 | // then the package that declared it. | restates |
| 3126 | // What each package publishes is in the repository, and the audit log | restates |
| 3127 | // states the same order. | restates |
| 3321 | // `workflow` never names `vocabulary`; reaching it is what "transitively" | restates |
| 3322 | // means, and it is applied before the package that reaches it. | restates |
| 3439 | /// A managed region reaches publication through the same override a | home repository_state/profile_apply.rs:797 |
| 3440 | /// declaration does. | home repository_state/profile_apply.rs:799 |
| 3532 | // Neither package of the cycle reached the repository. | restates |
| 3543 | // Nothing sits beside the package under that name, so no route | home profile.rs:850 |
| 3544 | // resolves the dependency. | home profile.rs:852 |
| 3557 | // Naming both is what distinguishes this from an absent profile the | home profile.rs:133 |
| 3558 | // adopter asked for by name. | home profile.rs:134 |
| 3703 | // `base` is in the repository but not in the selection, so the | home profile.rs:783 |
| 3704 | // incompatibility it would answer has no party to hold against. | home profile.rs:784 |
| 3723 | // No work anywhere in the set: the dependency is unchanged too, not | restates |
| 3724 | // only the package that was named. | restates |
| 3747 | // A dependant elsewhere in the worktree, with no `base` beside it. The | restates |
| 3748 | // earlier application of `base` is not a candidate for the selection. | home profile.rs:783 |
| 3770 | // The package beside the declaring package is the one its declaration | home profile.rs:850 |
| 3771 | // means. | home profile.rs:851 |
| 3791 | // A directory that is there under the dependency's name and holds no | home profile.rs:854 |
| 3792 | // readable package: passing over it would answer with bytes the adopter | home profile.rs:855 |
| 3793 | // did not put there. | home profile.rs:856 |
| 3818 | // The directory beside the declarant is named for the dependency but | home profile.rs:852 |
| 3819 | // holds a different package, so it is not that dependency and nothing | home profile.rs:853 |
| 3820 | // else answers either. | home profile.rs:854 |
| 3853 | /// Assert a rehearsal's per-target decisions against what the real run did. | restates |
| 3854 | /// | restates |
| 3855 | /// A rehearsal is only worth running if its decisions are the ones the | home profile/application.rs:29 |
| 3856 | /// publication makes, so every target it would create or update must have | restates |
| 3857 | /// changed and every target it called unchanged must not have. | restates |
| 3896 | // ======================================================================= | restates |
| 3899 | // ======================================================================= | restates |
| 3901 | /// A package publishing one file per named target, authored so a case can | restates |
| 3902 | /// state exactly how many targets a selection decides. | restates |
| 3935 | /// The one entry a report carries for `id`. | restates |
| 3945 | /// The targets `entry` decided `action` about, by repository-relative name. | restates |
| 3956 | /// The report states every target the selection cannot publish, not the | restates |
| 3957 | /// first one it reached, and the publication it precedes refuses exactly | restates |
| 3958 | /// that set — while the report itself writes nothing (REQ-01, REQ-03). | restates |
| 4025 | /// A selection this repository has not applied is reported from the | home profile.rs:700 |
| 4026 | /// location it was selected at, so an adopter inspects a package before | home profile.rs:1283 |
| 4027 | /// applying it (REQ-04). | home profile.rs:701 |
| 4060 | /// The report states the decision the publication then makes, target for | home repository_state/profile_apply.rs:775 |
| 4061 | /// target, because both read one decision (REQ-03). | home repository_state/profile_apply.rs:778 |
| 4080 | /// The canonical identity of the label-namespace declaration named | restates |
| 4081 | /// `namespace`, which is what a report names a declaration by. | home repository_state/profile_apply.rs:780 |
| 4082 | /// | restates |
| 4083 | /// An identity is the registry, declaration target, and local name; the | home repository_state/profile_apply.rs:112 |
| 4084 | /// value is deliberately not part of it, so any definition of the namespace | home repository_state/profile_apply.rs:154 |
| 4085 | /// answers with the same identity. | home repository_state/profile_apply.rs:154 |
| 4096 | /// The decision `entry` states for the declaration `identity`. | restates |
| 4106 | /// A declaration two selected packages define differently is stated by the | restates |
| 4107 | /// report as the decision it is — named by its semantic identity, beside the | restates |
| 4108 | /// packages defining it — and the publication it precedes refuses that | restates |
| 4109 | /// declaration for that same reason (REQ-01, REQ-02, REQ-03). | restates |
| 4172 | /// The report states what the selection would do to each declaration it | restates |
| 4173 | /// carries: a declaration the registry lacks is created, and after the | restates |
| 4174 | /// publication the same declaration is unchanged (REQ-01, REQ-03). | restates |
| 4207 | /// A selection final validation refuses, as it does one leaving a configured | restates |
| 4208 | /// projection stale, is refused by the rehearsal and stated by the report in | restates |
| 4209 | /// the words the application refuses in. | restates |
| 4254 | /// Every file an application changes, the ones it derives included, appears | restates |
| 4255 | /// in the report before it and the result after it. | restates |
| 4295 | /// A derived file the application deletes is reported as a removal. | restates |
| 4335 | /// Every dimension of the publication budget clears what the package model | restates |
| 4336 | /// can demand of it. | restates |
| 4337 | /// | home profile.rs:1145 |
| 4338 | /// The model bounds a package's file count and total size and says nothing | home profile.rs:1145 |
| 4339 | /// about how deep or how long its paths are, so what a publication can be | home profile.rs:1146 |
| 4340 | /// asked for is stated against those constants. The manifest names every | home profile.rs:1148 |
| 4341 | /// file the package holds and no source twice, so the package's declared | home profile.rs:1148 |
| 4342 | /// path lengths sum below its byte budget: it can need no more directories | home profile.rs:1149 |
| 4343 | /// than that, and no path of it can hold more components than that. | home profile.rs:1150 |
| 4364 | /// A package the model admits whose cost is driven by its directories rather | restates |
| 4365 | /// than by its files declares a capture the publication budget accepts. | restates |
| 4366 | /// | home profile.rs:1145 |
| 4367 | /// A bound reading the model's file count and assuming a path depth to go | home profile.rs:1145 |
| 4368 | /// with it would refuse an archive `pack` wrote. | home profile.rs:1147 |
| 4371 | /// Directory levels each file sits below, sharing none with another. | restates |
| 4406 | /// A root package depending on one sibling, selected by its directory, | restates |
| 4407 | /// with the size of the closure that selector reaches. | restates |

## Edits

Deletion line numbers refer to the dispatched file. Restoration line numbers refer to the edited file. The location wording was restored once on the error enum that owns the shared contract.

```text
deleted L31
deleted L32
deleted L33
deleted L34
deleted L35
deleted L36
deleted L114
deleted L121
deleted L122
deleted L123
deleted L137
deleted L138
deleted L144 (sentence only)
deleted L157
deleted L164
deleted L179
deleted L187
deleted L198
deleted L199
deleted L200
deleted L267
deleted L268
deleted L269
deleted L270
deleted L271
deleted L272
deleted L298
deleted L299
deleted L329
deleted L330
deleted L353
deleted L354
deleted L355
deleted L356
deleted L357
deleted L358
deleted L359
deleted L360 (sentence only)
deleted L367 (sentence only)
deleted L368
deleted L369
deleted L370
deleted L371
deleted L372
deleted L443
deleted L444
deleted L451
deleted L452
deleted L453
deleted L508
deleted L509
deleted L510
deleted L511
deleted L512
deleted L513
deleted L514
deleted L515
deleted L595
deleted L596
deleted L597
deleted L598 (sentence only)
deleted L625
deleted L626
deleted L627
deleted L628
deleted L751
deleted L752
deleted L753
deleted L761
deleted L762
deleted L763
deleted L765 (sentence only)
deleted L766
deleted L767
deleted L849
deleted L850
deleted L851
deleted L852
deleted L920
deleted L921
deleted L955
deleted L956
deleted L957
deleted L1228
deleted L1229
deleted L1274
deleted L1275
deleted L1276
deleted L1308
deleted L1309
deleted L1310
deleted L1311
deleted L1312
deleted L1313
deleted L1334
deleted L1335
deleted L1340 (sentence only)
deleted L1341
deleted L1372
deleted L1373
deleted L1377 (sentence only)
deleted L1378
deleted L1379
deleted L1508
deleted L1509 (sentence only)
deleted L1828
deleted L1829
deleted L2344
deleted L2345
deleted L2532
deleted L2533
deleted L2534
deleted L2535
deleted L2536 (sentence only)
deleted L3287
deleted L3288
deleted L3626
deleted L3627
deleted L3628
deleted L3723
deleted L3726
deleted L3895
deleted L3896
deleted L3897
deleted L3898
deleted L3899
deleted L3900
restored /// Location as the caller supplied it. at L114
restored /// Rehearse packing a package without writing the archive. at L348
restored /// Rehearse adding an archive without publishing its package tree. at L426
kept: 153, deleted: 118, restored: 3
```

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 1276 | Saturating throughout: a bound that wrapped would be smaller than the model demands. | Explains the overflow safeguard that keeps capture bounds from wrapping below the package model’s requirements. | `package_tree_capture_budget` |

LOST: 1

## Verbatim restorations applied

restored at L1153
restored: 1
