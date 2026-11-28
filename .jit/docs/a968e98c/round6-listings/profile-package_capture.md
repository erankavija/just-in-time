# crates/jit/src/profile/package_capture.rs — round 6 listing (a968e98c)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Audited package_capture.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-a968e98c-profile-package-capture/crates/jit/src/profile/package_capture.rs`). Line numbers in this table are from the start of the audit. An arrow gives the final line, and `+` marks a restored line. Home references use final line numbers. Comment excerpts omit leading indentation.

The file has one module overview line and no protected derives, doctests, or evidence pointers. The audit removed two inaccurate claims. `declared_sources` does no sorting, and a missing manifest returns `UnreadableSource`. The rustdoc sentence about carrying the authored manifest as written was already present at dispatch with its `///` marker.

| Line | Text (first 80 chars) | Decision | Category or delete reason | Home |
|---:|---|---|---|---|
| 1 | `//! Reading of a package tree from the repository files its manifest declares.` | keep | orientation | |
| 17 | `/// Which side owns the bytes of one declared package source.` | delete | enum name | restates |
| 20 | `/// The repository file the declaration targets, in the adopter-facing` | delete | target selection documented at owner | `manifest.rs:16` |
| 21 | `/// repository-relative spelling.` | delete | target representation documented at owner | `manifest.rs:293` |
| 23 | `/// The package's own directory, at the declared package-relative source.` | delete | package source ownership and spelling documented at owner | `manifest.rs:19` |
| 27 | `/// One source a manifest declares, and the side that owns its bytes.` | delete | struct and fields | restates |
| 30 | `/// Package-relative source the manifest declares.` | delete | source representation documented at owner | `manifest.rs:291` |
| 35 | `/// Why a package tree could not be captured.` | delete | error type name | restates |
| 38 → 31 | `/// A declared source is absent or unreadable.` | keep | contract | |
| 41 → 34 | `/// Package-relative source the manifest declares.` | keep | contract | |
| 43 → 36 | `/// Repository-relative path it was read from.` | keep | contract | |
| 45 | `/// Underlying filesystem error.` | delete | field type | restates |
| 48 | `/// A declared source is a symbolic link, whose target a capture would` | delete | variant name and shared open rule | `capability_fs.rs:472` |
| 49 | `/// otherwise follow out of the repository.` | delete | overstates what a leaf symlink would do | `capability_fs.rs:472` |
| 52 | `/// Package-relative source the manifest declares.` | delete | repeated error field representation | `package_capture.rs:34` |
| 54 | `/// Repository-relative path it names.` | delete | repeated error field representation | `package_capture.rs:36` |
| 57 → 45 | `/// A declared source is neither absent nor an ordinary file.` | keep | contract | |
| 60 | `/// Package-relative source the manifest declares.` | delete | repeated error field representation | `package_capture.rs:34` |
| 62 | `/// Repository-relative path it names.` | delete | repeated error field representation | `package_capture.rs:36` |
| 65 | `/// A declared source resolves outside the repository worktree.` | delete | variant and error message | restates |
| 71 | `/// Package-relative source the manifest declares.` | delete | repeated error field representation | `package_capture.rs:34` |
| 73 | `/// Repository-relative path it names.` | delete | repeated error field representation | `package_capture.rs:36` |
| 76 | `/// A declared target is not a path this repository layout can address.` | delete | variant and error message | restates |
| 79 | `/// Package-relative source the manifest declares.` | delete | repeated error field representation | `package_capture.rs:34` |
| 81 | `/// Repository-relative target it names.` | delete | target representation documented at owner | `manifest.rs:293` |
| 83 | `/// Layout classification failure.` | delete | field type | restates |
| 86 → 65 | `/// The captured manifest does not parse, or declares something invalid.` | keep | contract | |
| 89 → 68 | `/// Repository-relative path the manifest was read from.` | keep | contract | |
| 91 | `/// Package-model failure.` | delete | field type | restates |
| 94 | `/// The captured content is not a valid package, so nothing may be published` | delete | variant name and shared publication rule | `package_capture.rs:99` |
| 95 | `/// from it.` | delete | continuation of shared publication rule | `package_capture.rs:99` |
| 100 | `/// Every source a manifest declares, in canonical package-relative order,` | delete | function name with an inaccurate ordering claim | `package_capture.rs:76` |
| 101 | `/// paired with the side that owns its bytes.` | delete | return type | restates |
| 102 | `///` | delete | orphaned separator | restates |
| 103 | `/// The manifest itself is not among them: it is the input a capture reads` | delete | reserved name documented at owner | `package.rs:572` |
| 104 | `/// before it knows what else to draw, not something the manifest declares.` | delete | read and parse sequence | restates |
| 117 → 88 | `// A managed region's source is a fragment spliced into its target` | keep | rationale | |
| 118 → 89 | `// rather than a copy of it, so the package authors it whatever prefix` | keep | rationale | |
| 119 → 90 | `// it carries.` | keep | rationale | |
| 127 | `/// Everything else — the manifest, the install-only assets, the region sources` | delete | source ownership documented at owner | `manifest.rs:19` |
| 128 | `/// — is content the package itself carries, drawn from the package's own` | delete | source ownership documented at owner | `manifest.rs:19` |
| 129 | `/// directory.` | delete | continuation of source ownership rule | `manifest.rs:19` |
| 130 | `///` | delete | orphaned separator | restates |
| 131 | `/// Capture the package whose directory is `package_source`, drawing every live` | delete | function signature and shared source rule | `manifest.rs:16` |
| 132 | `/// asset from the repository file its declaration targets and everything else` | delete | shared source rule | `manifest.rs:16` |
| 133 | `/// from the package's own directory.` | delete | shared source rule | `manifest.rs:19` |
| 134 | `///` | delete | orphaned separator | restates |
| 135 → 98 | `/// The result holds exactly the manifest, the declared asset sources, and the` | keep | contract | |
| 136 → 99 | `/// declared region sources, validated as a package. Nothing is published: a` | keep | contract | |
| 137 → 100 | `/// caller decides where the tree goes.` | keep | contract | |
| 138 → 101 | `/// The manifest is the package author's and is carried as written.` | keep | contract | |
| 139 | `///` | delete | orphaned separator | restates |
| 140 | `/// # Errors` | delete | orphaned heading | restates |
| 141 | `///` | delete | orphaned separator | restates |
| 142 | `/// [`PackageCaptureError::InvalidManifest`] when the package's manifest is` | delete | valid condition documented on variant | `package_capture.rs:65` |
| 143 | `/// absent or does not parse; [`PackageCaptureError::UnreadableSource`] when a` | delete | missing-manifest case cited the wrong variant | `package_capture.rs:707` |
| 144 | `/// declared source is absent, naming both the declaration and the path;` | delete | absence and payload documented on variant | `package_capture.rs:31` |
| 145 | `/// [`PackageCaptureError::SymlinkedSource`],` | delete | refusal mapping | `package_capture.rs:220` |
| 146 | `/// [`PackageCaptureError::IrregularSource`] and` | delete | refusal mapping | `package_capture.rs:222` |
| 147 | `/// [`PackageCaptureError::SourceOutsideWorktree`] when a declared source is a` | delete | refusal mapping | `package_capture.rs:221` |
| 148 | `/// symbolic link, is not an ordinary file, or resolves outside the worktree,` | delete | refusal conditions at the open and error mappings | `package_capture.rs:218` |
| 149 | `/// each raised before any tree is composed;` | delete | fallible collection precedes tree assembly | restates |
| 150 | `/// [`PackageCaptureError::InvalidCapturedTree`] when the composed content does` | delete | validation error mapping | `package_capture.rs:149` |
| 151 | `/// not validate as a package, which includes a source carrying executable` | delete | shared validation rule | `package.rs:128` |
| 152 | `/// permission its declaration did not.` | delete | shared validation rule | `package.rs:130` |
| +106 | `// Every source below is opened through this one handle, so "inside the` | keep | invariant | |
| +107 | `// worktree" is established once, by the directory a capture may read,` | keep | invariant | |
| +108 | `// rather than re-derived from a pathname per source.` | keep | invariant | |
| 201 | `/// One file as it was read, with the mode the filesystem reported.` | delete | struct fields and retained same-object guarantee | `package_capture.rs:199` |
| 207 | `/// The repository path one declared source draws its bytes from.` | delete | function name and return type | restates |
| 235 | `/// The repository identity of one package-relative path under `package_source`.` | delete | function name, parameters, and return type | restates |
| 247 → 196 | `/// Read one declared source through a single no-follow open beneath the` | keep | contract | |
| 248 → 197 | `/// worktree handle.` | keep | contract | |
| 249 → 198 | `///` | keep | contract paragraph separator | |
| 250 | `/// The layout says where the source lives and the worktree root says whether a` | delete | worktree-relative derivation documented at owner | `package_capture.rs:251` |
| 251 | `/// capture may read it, so a source the layout places outside the worktree —` | delete | worktree-relative derivation documented at owner | `package_capture.rs:253` |
| 252 | `/// content under a data root that is not itself inside the worktree — is` | delete | worktree-relative derivation documented at owner | `package_capture.rs:251` |
| 253 | `/// refused without being opened at all. Everything after that is the open:` | delete | pre-open derivation documented at owner | `package_capture.rs:253` |
| 254 | `/// `cap_std` refuses a resolution that leaves the handle, so no ancestor can` | delete | shared confinement rule | `capability_fs.rs:472` |
| 255 | `/// redirect the read out of the worktree, and it refuses a link at the name` | delete | shared confinement rule | `capability_fs.rs:472` |
| 256 | `/// itself, so a symbolic link is reported rather than dereferenced.` | delete | shared leaf-link rule | `capability_fs.rs:472` |
| 257 | `///` | delete | redundant adjacent separator | restates |
| 258 → 199 | `/// The bytes and the mode both come from that one opened handle, so they` | keep | invariant | |
| 259 → 200 | `/// describe one object. Nothing here looks the name up a second time, which is` | keep | invariant | |
| 260 → 201 | `/// what stops something replacing the name between two lookups from deciding` | keep | rationale | |
| 261 → 202 | `/// either what a capture reads or what mode it is judged against.` | keep | rationale | |
| 310 → 251 | `/// The layout resolves the identity to its physical location — which is how a` | keep | rationale | |
| 311 → 252 | `/// target under the data root reaches the directory that root actually names —` | keep | rationale | |
| 312 → 253 | `/// and the worktree root then decides whether a capture may read it. Both are` | keep | contract | |
| 313 → 254 | `/// absolute paths the layout already holds, so this derives the name to open` | keep | rationale | |
| 314 → 255 | `/// rather than consulting the filesystem; the open itself is what enforces` | keep | rationale | |
| 315 → 256 | `/// containment.` | keep | rationale | |
| 405 | `/// A worktree holding a package's checked-in sources and the repository` | delete | fixture fields and setup | restates |
| 406 | `/// files its live assets draw from.` | delete | fixture setup | restates |
| 407 | `///` | delete | orphaned separator | restates |
| 408 → 346 | `/// The live sources are absent from the package directory, which is the` | keep | rationale | |
| 409 → 347 | `/// shape that makes the origin of a captured live asset observable: its` | keep | rationale | |
| 410 → 348 | `/// bytes can only have come from the repository file its declaration names.` | keep | rationale | |
| 524 | `/// A source the manifest stopped declaring is absent from the next capture,` | delete | test name and assertions | restates |
| 525 | `/// which is what makes the republication whole rather than additive.` | delete | exact result scope documented on capture | `package_capture.rs:98` |

## Part B

This table covers the baseline removals and marks the three lines restored during the audit. For the inaccurate missing-manifest and ordering claims, the cited homes show the actual behavior.

| Old line | Text (first 80 chars) | Verdict |
|---:|---|---|
| 2 | `//!` | restates |
| 3 | `//! A package is a directory: a manifest, the assets it declares, and the region` | home `package_capture.rs:98` |
| 4 | ``//! sources it declares. An asset declared under [`LIVE_ASSET_SOURCE_PREFIX`]`` | home `manifest.rs:14` |
| 5 | `//! names a repository file as its target and carries that file's bytes, so the` | home `manifest.rs:16` |
| 6 | `//! repository file is its authority and a capture draws the asset from there.` | home `manifest.rs:18` |
| 7 | `//! Everything else — the manifest, the install-only assets, the region sources` | home `manifest.rs:19` |
| 8 | `//! — is content the package itself carries, drawn from the package's own` | home `manifest.rs:19` |
| 9 | `//! directory. Which side owns a source is therefore data in the manifest rather` | home `manifest.rs:20` |
| 10 | `//! than an inventory this module keeps.` | home `manifest.rs:21` |
| 11 | `//!` | restates |
| 12 | `//! What a capture produces is exactly what the manifest declares: a source the` | home `package_capture.rs:98` |
| 13 | `//! manifest stopped declaring is absent from the result, and the tree is` | home `package_capture.rs:98` |
| 14 | `//! validated as a package before a caller publishes it. Because a live asset's` | home `package_capture.rs:99` |
| 15 | `//! bytes come from the repository file rather than from a checked-in copy, an` | home `manifest.rs:16` |
| 16 | `//! in-place edit to profile-owned content reaches the package that owns it, and` | home `package_capture.rs:691` |
| 17 | `//! the package identity a capture reports reflects that edit. The manifest is` | home `package_capture.rs:686` |
| 18 | `//! the package author's and is carried as written.` | home `package_capture.rs:101` |
| 19 | `//!` | restates |
| 20 | `//! Every source is read through one no-follow open beneath a handle on the` | home `package_capture.rs:196` |
| 21 | ``//! worktree root (`storage::capability_fs`), so that open is where containment`` | home `package_capture.rs:255` |
| 22 | `//! established rather than checked: a resolution leaving the worktree is` | home `capability_fs.rs:472` |
| 23 | `//! refused, a link at the name itself is refused, and the bytes and the mode a` | home `package_capture.rs:218` |
| 24 | `//! source is judged against both come from the handle it returns. Whether a` | home `package_capture.rs:199` |
| 25 | `//! source may be read at all is the layout's answer — it resolves each declared` | home `package_capture.rs:251` |
| 26 | `//! target, and one placed outside the worktree is refused before any open.` | home `package_capture.rs:253` |
| 27 | `//!` | restates |
| 28 | `//! Publication belongs to the caller — this module reads and validates, and the` | home `package_capture.rs:99` |
| 29 | `//! command layer packs or places the result.` | home `commands/profile.rs:364` |
| 45 | `/// Which side owns the bytes of one declared package source.` | restates |
| 48 | `/// The repository file the declaration targets, in the adopter-facing` | home `manifest.rs:16` |
| 49 | `/// repository-relative spelling.` | home `manifest.rs:293` |
| 51 | `/// The package's own directory, at the declared package-relative source.` | home `manifest.rs:19` |
| 55 | `/// One source a manifest declares, and the side that owns its bytes.` | restates |
| 58 | `/// Package-relative source the manifest declares.` | home `manifest.rs:291` |
| 60 | `/// Where a capture draws its bytes from.` | restates |
| 64 | `/// Why a package tree could not be captured.` | restates |
| 74 | `/// Underlying filesystem error.` | restates |
| 77 | `/// A declared source is a symbolic link, whose target a capture would` | home `capability_fs.rs:472` |
| 78 | `/// otherwise follow out of the repository.` | home `capability_fs.rs:472` |
| 81 | `/// Package-relative source the manifest declares.` | home `package_capture.rs:34` |
| 83 | `/// Repository-relative path it names.` | home `package_capture.rs:36` |
| 89 | `/// Package-relative source the manifest declares.` | home `package_capture.rs:34` |
| 91 | `/// Repository-relative path it names.` | home `package_capture.rs:36` |
| 94 | `/// A declared source resolves outside the repository worktree.` | restates |
| 100 | `/// Package-relative source the manifest declares.` | home `package_capture.rs:34` |
| 102 | `/// Repository-relative path it names.` | home `package_capture.rs:36` |
| 105 | `/// A declared target is not a path this repository layout can address.` | restates |
| 108 | `/// Package-relative source the manifest declares.` | home `package_capture.rs:34` |
| 110 | `/// Repository-relative target it names.` | home `manifest.rs:293` |
| 112 | `/// Layout classification failure.` | restates |
| 120 | `/// Package-model failure.` | restates |
| 123 | `/// The captured content is not a valid package, so nothing may be published` | home `package_capture.rs:99` |
| 124 | `/// from it.` | home `package_capture.rs:99` |
| 129 | `/// Every source a manifest declares, in canonical package-relative order,` | home `package_capture.rs:76` |
| 130 | `/// paired with the side that owns its bytes.` | restates |
| 131 | `///` | restates |
| 132 | `/// The manifest itself is not among them: it is the input a capture reads` | home `package.rs:572` |
| 133 | `/// before it knows what else to draw, not something the manifest declares.` | home `package.rs:573` |
| 156 | ``/// Capture the package whose directory is `package_source`, drawing every live`` | home `manifest.rs:16` |
| 157 | `/// asset from the repository file its declaration targets and everything else` | home `manifest.rs:16` |
| 158 | `/// from the package's own directory.` | home `manifest.rs:19` |
| 159 | `///` | restates |
| 163 | `///` | restates |
| 164 | `/// # Errors` | restates |
| 165 | `///` | restates |
| 166 | ``/// [`PackageCaptureError::InvalidManifest`] when the package's manifest is`` | home `package_capture.rs:65` |
| 167 | ``/// absent or does not parse; [`PackageCaptureError::UnreadableSource`] when a`` | home `package_capture.rs:707` |
| 168 | `/// declared source is absent, naming both the declaration and the path;` | home `package_capture.rs:31` |
| 169 | ``/// [`PackageCaptureError::SymlinkedSource`],`` | home `package_capture.rs:220` |
| 170 | ``/// [`PackageCaptureError::IrregularSource`] and`` | home `package_capture.rs:222` |
| 171 | ``/// [`PackageCaptureError::SourceOutsideWorktree`] when a declared source is a`` | home `package_capture.rs:221` |
| 172 | `/// symbolic link, is not an ordinary file, or resolves outside the worktree,` | home `package_capture.rs:218` |
| 173 | `/// each raised before any tree is composed;` | restates |
| 174 | ``/// [`PackageCaptureError::InvalidCapturedTree`] when the composed content does`` | home `package_capture.rs:149` |
| 175 | `/// not validate as a package, which includes a source carrying executable` | home `package.rs:128` |
| 176 | `/// permission its declaration did not.` | home `package.rs:130` |
| 181 | `// Every source below is opened through this one handle, so "inside the` | restore |
| 182 | `// worktree" is established once, by the directory a capture may read,` | restore |
| 183 | `// rather than re-derived from a pathname per source.` | restore |
| 211 | `// The mode that was read decides validity below, so a source carrying` | home `package.rs:128` |
| 212 | `// permission its declaration did not is refused.` | home `package.rs:130` |
| 230 | `/// One file as it was read, with the mode the filesystem reported.` | home `package_capture.rs:199` |
| 236 | `/// The repository path one declared source draws its bytes from.` | restates |
| 264 | ``/// The repository identity of one package-relative path under `package_source`.`` | restates |
| 279 | `/// The layout says where the source lives and the worktree root says whether a` | home `package_capture.rs:251` |
| 280 | `/// capture may read it, so a source the layout places outside the worktree —` | home `package_capture.rs:253` |
| 281 | `/// content under a data root that is not itself inside the worktree — is` | home `package_capture.rs:251` |
| 282 | `/// refused without being opened at all. Everything after that is the open:` | home `package_capture.rs:253` |
| 283 | ``/// `cap_std` refuses a resolution that leaves the handle, so no ancestor can`` | home `capability_fs.rs:472` |
| 284 | `/// redirect the read out of the worktree, and it refuses a link at the name` | home `capability_fs.rs:472` |
| 285 | `/// itself, so a symbolic link is reported rather than dereferenced.` | home `capability_fs.rs:472` |
| 286 | `///` | restates |
| 339 | `/// Where one declared source sits relative to the worktree root.` | restates |
| 340 | `///` | restates |
| 378 | `/// A manifest declaring two live assets drawn from repository files, one` | restates |
| 379 | `/// install-only asset and one region source the package itself carries.` | restates |
| 421 | `/// The declaration of the live asset a test drops to observe a capture that` | restates |
| 422 | `/// no longer carries it.` | restates |
| 429 | `/// Write one file, creating its parents, with the mode its role calls for.` | restates |
| 441 | `/// A worktree holding a package's checked-in sources and the repository` | restates |
| 442 | `/// files its live assets draw from.` | restates |
| 443 | `///` | restates |
| 495 | `/// Each declared source is drawn from the side that owns it: a live asset` | restates |
| 496 | `/// from the repository file its declaration targets, everything else from` | restates |
| 497 | `/// the package's own directory, with the manifest alongside them.` | restates |
| 542 | `/// The captured tree carries exactly the manifest, the declared asset` | restates |
| 543 | `/// sources and the declared region sources, and nothing else.` | restates |
| 565 | `/// A source the manifest stopped declaring is absent from the next capture,` | restates |
| 566 | `/// which is what makes the republication whole rather than additive.` | home `package_capture.rs:98` |
| 587 | `/// A file mode is published from the declaration that names it, so a` | home `manifest.rs:112` |
| 588 | `/// declared-executable asset is captured executable however its repository` | home `manifest.rs:112` |
| 589 | `/// file is stored, and nothing else is.` | home `manifest.rs:113` |
| 632 | `/// The mode a source is judged against is the mode of the very object whose` | home `package_capture.rs:199` |
| 633 | `/// bytes were captured, taken from one opened handle rather than from a` | home `package_capture.rs:199` |
| 634 | `/// separate look at the name.` | home `package_capture.rs:200` |
| 635 | `///` | restates |
| 636 | `/// Observed by moving only the mode: the same declaration over the same` | restates |
| 637 | `/// unchanged bytes is admitted, refused, and admitted again as the file's` | restates |
| 638 | `/// executable bit is set and cleared, and the bytes captured either side of` | restates |
| 639 | `/// the refusal are identical. A mode read from anywhere other than the` | restates |
| 640 | `/// source that supplied those bytes could not track that.` | home `package_capture.rs:199` |
| 675 | `/// A repository file carrying executable permission its declaration did not` | home `package.rs:128` |
| 676 | `/// is refused, so a capture cannot quietly widen what a package publishes.` | home `package.rs:130` |
| 701 | `/// A declared target that is a symbolic link is refused rather than` | restates |
| 702 | `/// dereferenced, so a link cannot decide what a package carries.` | home `capability_fs.rs:472` |
| 722 | `/// A declared target reached through a link out of the worktree is refused,` | restates |
| 723 | `/// so nothing outside the repository reaches a package.` | home `capability_fs.rs:472` |
| 743 | `/// A declared source that is not an ordinary file is refused, naming it.` | restates |
| 761 | `/// A declared source with no file behind it names both the declaration and` | restates |
| 762 | `/// the path it was drawn from, on either side of the draw.` | restates |
| 797 | `/// Capturing twice from unchanged sources answers one identity, and an` | restates |
| 798 | `/// in-place edit to an owned repository file changes it — which is what` | restates |
| 799 | `/// makes re-applying a captured package reconcile that edit.` | history |
| 826 | `/// A package directory with no manifest is reported as an invalid manifest` | home `package_capture.rs:707` |
| 827 | `/// naming the path, rather than as an empty package.` | home `package_capture.rs:708` |

## Edits:

Deletion numbers refer to the dispatch revision. Restoration numbers refer to the final file. `git diff --check` passed, and all non-comment lines match both the dispatch revision and `9aee8fecb` byte for byte. Build and test validation remains with the lead as requested.

```text
deleted L17
deleted L20
deleted L21
deleted L23
deleted L27
deleted L30
deleted L35
deleted L45
deleted L48
deleted L49
deleted L52
deleted L54
deleted L60
deleted L62
deleted L65
deleted L71
deleted L73
deleted L76
deleted L79
deleted L81
deleted L83
deleted L91
deleted L94
deleted L95
deleted L100
deleted L101
deleted L102
deleted L103
deleted L104
deleted L127
deleted L128
deleted L129
deleted L130
deleted L131
deleted L132
deleted L133
deleted L134
deleted L139
deleted L140
deleted L141
deleted L142
deleted L143
deleted L144
deleted L145
deleted L146
deleted L147
deleted L148
deleted L149
deleted L150
deleted L151
deleted L152
restored // Every source below is opened through this one handle, so "inside the at L106
restored // worktree" is established once, by the directory a capture may read, at L107
restored // rather than re-derived from a pathname per source. at L108
deleted L201
deleted L207
deleted L235
deleted L250
deleted L251
deleted L252
deleted L253
deleted L254
deleted L255
deleted L256
deleted L257
deleted L405
deleted L406
deleted L407
deleted L524
deleted L525

kept: 30, deleted: 67, restored: 3
```

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 166 | [`PackageCaptureError::InvalidManifest`] when the package's manifest is absent or does not parse; [`PackageCaptureError::UnreadableSource`] when a declared source is absent, naming both the declaration and the path; [`PackageCaptureError::SymlinkedSource`], [`PackageCaptureError::IrregularSource`] and [`PackageCaptureError::SourceOutsideWorktree`] when a declared source is a symbolic link, is not an ordinary file, or resolves outside the worktree, each raised before any tree is composed; [`PackageCaptureError::InvalidCapturedTree`] when the composed content does not validate as a package, which includes a source carrying executable permission its declaration did not. | The ordering guarantee that these refusals happen before tree composition has no remaining comment. | `capture_package_tree` |
| 279 | The layout says where the source lives and the worktree root says whether a capture may read it, so a source the layout places outside the worktree — content under a data root that is not itself inside the worktree — is refused without being opened at all. | Refusal before any open is an ordering and containment guarantee; the remaining comments do not state it. | `read_confined` |
| 797 | Capturing twice from unchanged sources answers one identity, and an in-place edit to an owned repository file changes it — which is what makes re-applying a captured package reconcile that edit. | The test still asserts the identity changes, but the rationale connecting capture to reconciliation on re-apply is no longer stated. | `test_capture_package_tree_identity_follows_an_edit_to_an_owned_repository_file` |

LOST: 3

## Verbatim restorations applied

restored at L103
restored at L211
restored at L688
restored: 3
