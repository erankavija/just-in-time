# crates/jit/src/profile/package_archive.rs — round 6 listing (a968e98c)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

Edited only package_archive.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-a968e98c-profile-package-archive/crates/jit/src/profile/package_archive.rs`). The module overview is one line, and the decoder again documents that it rejects unknown metadata fields. The non-comment lines match the dispatch revision byte for byte. The start-commit code tokens match after accounting for inherited trailing-comma formatting, the evidence citation is intact, and `git diff --check` passed. Build and test validation remains with the lead.

## Part A

An arrow maps a dispatch line to its final line. A single number on a delete row is the dispatch line. Home line numbers refer to the current files. `package_archive.rs`, `package.rs`, and `manifest.rs` are under `crates/jit/src/profile/`. `test_utils.rs` and `commands/profile.rs` are relative to `crates/jit/src/`.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---|---|---|---|---|
| 1 | //! The portable file one package travels in, and the read that verifies it. | keep | orientation | — |
| 2 | //! A package is a directory. Handing one to somebody means handing over a | delete | setup narration | restates |
| 3 | //! directory, which says nothing about what was copied or whether it arrived | delete | setup narration | restates |
| 4 | //! whole. This module gives a package one file that states which package it is | delete | setup narration | restates |
| 5 | //! and what its content hashes to, and one read that holds an arrival against | delete | reader contract | package_archive.rs:207 |
| 6 | //! that statement before anything is placed in a repository. | delete | reader contract | package_archive.rs:207 |
| 27 | /// Mode a directory entry must carry to be admitted. | delete | constant name | restates |
| 28 | /// | delete | orphaned separator | restates |
| 29 | /// Packing writes no directory entry, but the format still defines the mode of | delete | packing shape and directory mode | package_archive.rs:38,354 |
| 30 | /// one it will read, because an entry property that is admitted without being | delete | directory mode validation | package_archive.rs:354 |
| 31→22 | /// The | keep | rationale | — |
| 32→23 | /// conventional mode is what a `tar -c` repack of an extracted package writes, | keep | rationale | — |
| 33→24 | /// so defining it here refuses an unexpected mode without refusing portability. | keep | rationale | — |
| 40 | /// Maximum bytes the archive metadata may occupy. | delete | constant name | restates |
| 41 | /// | delete | orphaned separator | restates |
| 42→31 | /// The metadata is four scalars, so this is generous by three orders of | keep | rationale | — |
| 43→32 | /// magnitude; it exists so a hostile archive cannot make the read allocate for | keep | rationale | — |
| 44→33 | /// a metadata entry that claims to be enormous. | keep | rationale | — |
| 49 | /// Maximum number of tar entries one package archive may hold. | delete | constant name | restates |
| 50 | /// | delete | orphaned separator | restates |
| 51→38 | /// Packing writes the metadata entry and one entry per package file, and | keep | rationale | — |
| 52→39 | /// nothing else, so an archive this build produces holds at most | keep | rationale | — |
| 53→40 | /// `MAX_PROFILE_PACKAGE_FILES + 1` entries whatever shape the package's paths | keep | rationale | — |
| 54→41 | /// have. | keep | rationale | — |
| 55 | /// archive the read refuses for holding too many entries. | delete | round-trip guarantee | package_archive.rs:159 |
| 56 | /// | delete | orphaned separator | restates |
| 57→42 | /// The bound admitted is twice that, which leaves room for an archive another | keep | rationale | — |
| 58→43 | /// tar wrote carrying a directory entry per file as well, and refuses beyond it | keep | rationale | — |
| 59→44 | /// so an archive of many empty entries cannot run the read forever. | keep | rationale | — |
| 60→45 | /// Nothing in this codebase | keep | rationale | — |
| 61→46 | /// extracts an archive to disk — the read builds a value, and publication | keep | rationale | — |
| 62→47 | /// creates the directories a tree needs from the file paths themselves — so a | keep | rationale | — |
| 63→48 | /// directory entry would have no consumer. It would also make what the archive | keep | rationale | — |
| 64→49 | /// carries depend on the shape of a package's paths rather than on its file | keep | rationale | — |
| 65→50 | /// count, and the package model bounds file count while leaving path depth | keep | rationale | — |
| 66→51 | /// unconstrained: a package of many single-file directories would produce an | keep | rationale | — |
| 67→52 | /// archive with more entries than any bound derived from its file count. | keep | rationale | — |
| 68 | /// | delete | trailing separator | restates |
| 71 | /// Maximum bytes one package archive may occupy. | delete | constant name | restates |
| 72 | /// | delete | orphaned separator | restates |
| 73 | /// Derived from what the package model actually bounds, so an archive this | delete | round-trip guarantee | package_archive.rs:159 |
| 74 | /// build produces is always under it. | delete | round-trip guarantee | package_archive.rs:159 |
| 75 | /// | delete | orphaned separator | restates |
| 76→55 | /// Two things a package can carry grow the archive, and the model bounds each | keep | rationale | — |
| 77→56 | /// by `MAX_PROFILE_PACKAGE_BYTES`. Paths are | keep | rationale | — |
| 78→57 | /// bounded there from the other side: every file a package holds beside the | keep | rationale | — |
| 79→58 | /// manifest is one the manifest declares by name, and no source may be declared | keep | rationale | — |
| 80→59 | /// twice, so the package's path lengths sum to less than the manifest's own | keep | rationale | — |
| 81→60 | /// size — which is itself part of that same budget. | keep | rationale | — |
| 82→61 | /// | keep | rationale | — |
| 83→62 | /// The rest is framing, per entry: a 512-byte header, content padded up to the | keep | rationale | — |
| 84→63 | /// next block, and, for a path too long to sit in the header, a long-name entry | keep | rationale | — |
| 85→64 | /// with a header and its own padded payload. Four blocks per file entry cover | keep | rationale | — |
| 86→65 | /// all four terms, the metadata entry costs its bound plus two blocks, and the | keep | rationale | — |
| 87→66 | /// end-of-archive marker is two more. | keep | rationale | — |
| 102 | /// Archive wire version. | delete | field name | restates |
| 104 | /// Stable identifier the packaged manifest declares. | delete | metadata agreement | package_archive.rs:483 |
| 106 | /// Semantic version the packaged manifest declares. | delete | metadata agreement | package_archive.rs:483 |
| 108 | /// Identity digest of the packaged content. | delete | metadata layout | package_archive.rs:319 |
| 116 | /// Entry name as the archive spells it. | delete | stored entry name | package_archive.rs:410 |
| 125 | /// Repeated entry name. | delete | error display | restates |
| 134 | /// Mode the entry carries. | delete | error display | restates |
| 136 | /// Mode the manifest declares for it. | delete | manifest mode rule | manifest.rs:112 |
| 150 | /// Version this build reads. | delete | error display | restates |
| 158 | /// Metadata field that disagrees. | delete | error display | restates |
| 160 | /// Value the metadata states. | delete | error display | restates |
| 162 | /// Value the packaged manifest declares. | delete | error display | restates |
| 170 | /// Digest the archive carries. | delete | error display | restates |
| 172 | /// Digest recomputed from the extracted content. | delete | error display | restates |
| 189→154 | /// The bytes are a function of the package alone: entries are written in | keep | contract | — |
| 190→155 | /// canonical package order through `reproducible_tar_header`, so packing the | keep | contract | — |
| 191→156 | /// same package twice produces the same file, and packing it on another machine | keep | contract | — |
| 192→157 | /// produces that same file again. | keep | contract | — |
| 193→158 | /// | keep | contract | — |
| 194→159 | /// Every package the model accepts packs into an archive the read accepts. | keep | contract | — |
| 195→160 | /// | keep | contract | — |
| 196→161 | /// Each file is written with the mode its manifest declaration implies rather | keep | contract | — |
| 197→162 | /// than with any mode the package directory happened to carry, so the manifest | keep | contract | — |
| 198→163 | /// stays the authority on which assets are executable. | keep | contract | — |
| 199→164 | /// | keep | contract | — |
| 200→165 | /// Ownership and timestamps are the deliberate exception. Packing zeroes them | keep | contract | — |
| 201→166 | /// so an archive is reproducible, and the read consults neither, so neither can | keep | contract | — |
| 202→167 | /// make the read do anything — they carry no meaning to hold them to. | keep | contract | — |
| 203→168 | /// | keep | contract | — |
| 204→169 | /// # Errors | keep | contract | — |
| 205→170 | /// | keep | contract | — |
| 206→171 | /// [`PackageArchiveError::MetadataSerialization`] when the metadata cannot be | keep | contract | — |
| 207→172 | /// encoded, and [`PackageArchiveError::Io`] when the in-memory tar writer | keep | contract | — |
| 208→173 | /// fails. | keep | contract | — |
| 242→207 | /// The read is total before it returns anything: every entry is admitted or | keep | contract | — |
| 243→208 | /// refused, the content is validated as a package, its identity is recomputed | keep | contract | — |
| 244→209 | /// from the extracted bytes, and the metadata's identity, version, and digest | keep | contract | — |
| 245→210 | /// are held against that. | keep | contract | — |
| 246 | /// repository can publish, whose identity is the one the archive claimed. | delete | reader guarantee | package_archive.rs:207 |
| 247→211 | /// | keep | contract | — |
| 248→212 | /// The digest travels inside the archive, so | keep | rationale | — |
| 249→213 | /// whoever can rewrite the content can rewrite the digest with it. Recomputing | keep | rationale | — |
| 250→214 | /// it from the extracted content detects truncation, corruption in transit, and | keep | rationale | — |
| 251→215 | /// accidental modification. It says nothing about who produced the archive, and | keep | rationale | — |
| 252→216 | /// it is not a signature: the channel an adopter obtained the archive over is | keep | rationale | — |
| 253→217 | /// what carries that. | keep | rationale | — |
| 254→218 | /// | keep | rationale | — |
| 255→219 | /// Every byte of an arriving archive is untrusted, so the read refuses rather | keep | contract | — |
| 256→220 | /// than repairs. | keep | contract | — |
| 257 | /// | delete | orphaned separator | restates |
| 258 | /// # Errors | delete | orphaned heading | restates |
| 259 | /// | delete | orphaned separator | restates |
| 260 | /// Every [`PackageArchiveError`]: an entry of an inadmissible kind, an unsafe | delete | kind and path errors | package_archive.rs:89,93 |
| 261 | /// or unexpected entry name, a repeated entry, a mode the packaged manifest | delete | layout, duplicate and mode errors | package_archive.rs:95,97,102 |
| 262 | /// does not declare, absent metadata, metadata that is not the recognized wire | delete | required metadata and wire checks | package_archive.rs:405,463 |
| 263 | /// or states a version this build does not read, content over the package | delete | version and bounds checks | package_archive.rs:224,313 |
| 264 | /// bounds, content that is not a valid package, and a digest the extracted | delete | package validation and identity check | package_archive.rs:207 |
| 265 | /// content does not reproduce. | delete | identity check | package_archive.rs:209 |
| 276 | // The manifest is read before the tree is composed, for the same reason a | delete | manifest-first order | package_archive.rs:238 |
| 277 | // capture reads it first: it is what says which sources exist and which of | delete | manifest validation | package.rs:92 |
| 278 | // them are executable, and neither answer may come from the archive. | delete | manifest mode rule | manifest.rs:112 |
| 296 | // What the entries carried, which is what lets the shared package | delete | executable-source input contract | package.rs:128 |
| 297 | // validation refuse an executable no declaration accounts for. | delete | shared package validation | package.rs:135 |
| 363→313 | /// The bounds are applied to running counts as the walk proceeds — before an | keep | contract | — |
| 364→314 | /// entry's declared size is trusted, and again against the bytes actually read | keep | contract | — |
| 365→315 | /// — so an archive over budget is refused while it is being read rather than | keep | contract | — |
| 366→316 | /// after its bytes have been held. | keep | contract | — |
| 367→317 | /// | keep | contract | — |
| 368→318 | /// An uncompressed tar with a fixed layout: one metadata entry at the archive | keep | contract | — |
| 369→319 | /// root naming the package and carrying its identity digest, and one entry per | keep | contract | — |
| 370→320 | /// package file, each named under a single `package/` prefix. | keep | contract | — |
| 371 | /// written, and nothing outside that layout is admitted. | delete | writer shape and layout refusal | package_archive.rs:38,397 |
| 372→321 | /// | keep | contract | — |
| 373→322 | /// The archive is uncompressed by decision: an inflating layer's expanded size | keep | rationale | — |
| 374→323 | /// is not knowable before inflation, so the bounds this module enforces during | keep | rationale | — |
| 375→324 | /// extraction could not be enforced at all. | keep | rationale | — |
| 376 | /// | delete | orphaned separator | restates |
| 377 | /// Entry names are validated as safe relative paths before any | delete | archive path validation | package_archive.rs:410 |
| 378 | /// content is admitted, only regular files and directories are admitted at all, | delete | kind restriction | package_archive.rs:89 |
| 379 | /// and the package bounds are enforced against running counts as entries are | delete | running bounds | package_archive.rs:313 |
| 380 | /// read rather than after they have landed. | delete | running bounds | package_archive.rs:313 |
| 407 | // It is admitted so a repack by | delete | repack rationale | package_archive.rs:22 |
| 408 | // ordinary tools still reads, and held to its name and to the mode | delete | repack rationale and directory checks | package_archive.rs:22,351 |
| 409 | // the format defines, because nothing about an entry is taken on | delete | directory mode check | package_archive.rs:354 |
| 410 | // trust for being unused. | delete | directory mode check | package_archive.rs:354 |
| 470 | /// The name one entry carries, refused unless it is a safe relative path. | delete | archive path validation | package_archive.rs:410 |
| 471 | /// | delete | orphaned separator | restates |
| 472→410 | /// The name is taken as the archive stored it rather than as a platform would | keep | contract | — |
| 473→411 | /// resolve it, and the shared repository-input rule decides it: an absolute | keep | contract | — |
| 474→412 | /// path, a `..` component, a drive or UNC prefix, a backslash, a control | keep | contract | — |
| 475→413 | /// character, or an empty segment is refused here, before the entry's kind is | keep | contract | — |
| 476→414 | /// even consulted. | keep | contract | — |
| 483→421 | // A tar directory entry conventionally carries a trailing separator, which | keep | rationale | — |
| 484→422 | // the shared path rule refuses as an empty final segment. | keep | rationale | — |
| 495→433 | /// The one comparison every entry's mode goes through, whether the definition | keep | invariant | — |
| 496→434 | /// comes from the manifest's own declaration or from the archive format | keep | invariant | — |
| 497→435 | /// (`@/inv/convention-convergence`). | keep | evidence | — |
| 498 | /// here. | delete | mode check invariant | package_archive.rs:433 |
| 499→436 | /// | keep | invariant | — |
| 500→437 | /// Every entry is held to a mode, compared and never adopted. | keep | invariant | — |
| 501 | /// mode is the one its manifest declaration implies. | delete | manifest mode rule | manifest.rs:112 |
| 513 | /// Hold a partially extracted package against the bounds the package model | delete | running bounds | package_archive.rs:313 |
| 514 | /// imposes, so the walk stops at the bound rather than after it. | delete | running bounds | package_archive.rs:313 |
| —→463 | /// Decode the archive metadata through the same strict discipline a manifest is | keep | contract | — |
| —→464 | /// decoded with: unknown fields are refused rather than ignored. | keep | contract | — |
| 571 | /// One archive entry as a test states it, so a test can hand over exactly | delete | fixture type | restates |
| 572 | /// the archive an adversary would. | delete | fixture type | restates |
| 610 | /// Build one archive from stated entries under the same header discipline | delete | builder implementation | restates |
| 611 | /// the production writer uses, so a rebuilt archive differs from a packed | delete | test baseline rationale | package_archive.rs:572 |
| 612 | /// one only where the test says it does. | delete | test baseline rationale | package_archive.rs:572 |
| 613 | /// | delete | orphaned separator | restates |
| 614→544 | /// The name is written into the header field rather than through the tar | keep | rationale | — |
| 615→545 | /// writer's path API, which refuses the very names this suite has to be | keep | rationale | — |
| 616→546 | /// able to hand over: an absolute path and a traversal are exactly what an | keep | rationale | — |
| 617→547 | /// adversary writes, and a defence never handed a hostile name is a defence | keep | rationale | — |
| 618→548 | /// never tested. | keep | rationale | — |
| 619 | /// extension is involved. | delete | fixture assertion | restates |
| 643 | /// The refusal one perturbation of the fixture archive produces. | delete | function signature | restates |
| 644 | /// | delete | orphaned separator | restates |
| 645→572 | /// The same rebuild without the perturbation is read first and must be | keep | rationale | — |
| 646→573 | /// accepted, so a refusal observed here was caused by what the test changed | keep | rationale | — |
| 647→574 | /// rather than by the rebuild itself. | keep | rationale | — |
| 706→633 | // The fixture declares one executable asset and ships its bytes without | keep | rationale | — |
| 707→634 | // the permission, so the published mode can only have come from the | keep | rationale | — |
| 708→635 | // manifest. | keep | rationale | — |
| 880→807 | /// An entry that would be refused for a different reason, appended after | keep | rationale | — |
| 881→808 | /// whatever a bounds test puts over budget. | keep | rationale | — |
| 882→809 | /// | keep | rationale | — |
| 883→810 | /// Which refusal comes back is what says *when* the bound was applied. | keep | rationale | — |
| 884 | /// bound applied to running counts stops at the oversized content and | delete | running bounds | package_archive.rs:313 |
| 885 | /// reports the budget; a bound applied to the whole extraction afterwards | delete | error ordering rationale | package_archive.rs:810 |
| 886 | /// would walk on and report this entry instead — which is the difference | delete | error ordering rationale | package_archive.rs:810 |
| 887 | /// between refusing a size bomb and holding one first. | delete | running bounds | package_archive.rs:313 |
| 920 | /// The package's own byte bound stops the walk before the bytes past it are | delete | running bounds | package_archive.rs:313 |
| 921 | /// held, so an oversized archive is not a memory-exhaustion primitive. | delete | running bounds | package_archive.rs:313 |
| 943 | /// The | delete | fixture assertion | restates |
| 944 | /// fixture nests one of its sources two directories deep, so an archive | delete | fixture assertion | restates |
| 945 | /// that described its directories would have entries to show for them. | delete | fixture assertion | restates |
| 1013 | /// The bounds are the thing under test, so the package is the worst case | delete | shared fixture bounds | test_utils.rs:1580 |
| 1014 | /// the model permits — file count at the maximum, size at the budget, and | delete | shared fixture bounds | test_utils.rs:1584 |
| 1015 | /// every source path too long for a tar header field, so each file also | delete | shared fixture path lengths | test_utils.rs:1588 |
| 1016 | /// costs a long-name entry. Asserting against the constants rather than | delete | shared fixture and assertion | test_utils.rs:1588 |
| 1017 | /// against measured numbers is what keeps this test tracking the bounds if | delete | test assertion | restates |
| 1018 | /// they ever move. | delete | test assertion | restates |
| 1057 | /// A file larger than a package archive may be is refused before it is | delete | pre-parse size check | package_archive.rs:326 |
| 1058 | /// parsed at all, so an enormous file handed over as an archive is not a | delete | pre-parse size check | package_archive.rs:326 |
| 1059 | /// memory-exhaustion primitive either. | delete | input bound before allocation | commands/profile.rs:445 |

## Part B

Old line numbers refer to `9aee8fecb`. The two `restore` rows record start-commit lines that the dispatch revision had removed.

| old line | text (first 80 chars) | verdict |
|---|---|---|
| 2 | //! | restates |
| 3 | //! A package is a directory. Handing one to somebody means handing over a | restates |
| 4 | //! directory, which says nothing about what was copied or whether it arrived | restates |
| 5 | //! whole. This module gives a package one file that states which package it is | restates |
| 6 | //! and what its content hashes to, and one read that holds an arrival against | home package_archive.rs:207 |
| 7 | //! that statement before anything is placed in a repository. | home package_archive.rs:207 |
| 8 | //! | restates |
| 9 | //! # What the archive holds | restates |
| 10 | //! | restates |
| 11 | //! An uncompressed tar with a fixed layout: one metadata entry at the archive | home package_archive.rs:318 |
| 12 | //! root naming the package and carrying its identity digest, and one entry per | home package_archive.rs:319 |
| 13 | //! package file, each named under a single `package/` prefix. Nothing else is | home package_archive.rs:320 |
| 14 | //! written, and nothing outside that layout is admitted. | home package_archive.rs:397 |
| 15 | //! | restates |
| 16 | //! There are deliberately no directory entries. Nothing in this codebase | home package_archive.rs:38 |
| 17 | //! extracts an archive to disk — the read builds a value, and publication | home package_archive.rs:46 |
| 18 | //! creates the directories a tree needs from the file paths themselves — so a | home package_archive.rs:47 |
| 19 | //! directory entry would have no consumer. It would also make what the archive | home package_archive.rs:48 |
| 20 | //! carries depend on the shape of a package's paths rather than on its file | home package_archive.rs:49 |
| 21 | //! count, and the package model bounds file count while leaving path depth | home package_archive.rs:50 |
| 22 | //! unconstrained: a package of many single-file directories would produce an | home package_archive.rs:51 |
| 23 | //! archive with more entries than any bound derived from its file count. The | home package_archive.rs:52 |
| 24 | //! bounds below are provable because the entry count is not a function of path | home package_archive.rs:38 |
| 25 | //! shape. | home package_archive.rs:40 |
| 26 | //! | restates |
| 27 | //! The archive is uncompressed by decision: an inflating layer's expanded size | home package_archive.rs:322 |
| 28 | //! is not knowable before inflation, so the bounds this module enforces during | home package_archive.rs:323 |
| 29 | //! extraction could not be enforced at all. | home package_archive.rs:324 |
| 30 | //! | restates |
| 31 | //! # What the digest establishes | restates |
| 32 | //! | restates |
| 33 | //! Integrity, not authenticity. The digest travels inside the archive, so | home package_archive.rs:212 |
| 34 | //! whoever can rewrite the content can rewrite the digest with it. Recomputing | home package_archive.rs:213 |
| 35 | //! it from the extracted content detects truncation, corruption in transit, and | home package_archive.rs:214 |
| 36 | //! accidental modification. It says nothing about who produced the archive, and | home package_archive.rs:215 |
| 37 | //! it is not a signature: the channel an adopter obtained the archive over is | home package_archive.rs:216 |
| 38 | //! what carries that. | home package_archive.rs:217 |
| 39 | //! | restates |
| 40 | //! # Reading an archive is reading hostile input | restates |
| 41 | //! | restates |
| 42 | //! Every byte of an arriving archive is untrusted, so the read refuses rather | home package_archive.rs:219 |
| 43 | //! than repairs. Entry names are validated as safe relative paths before any | home package_archive.rs:410 |
| 44 | //! content is admitted, only regular files and directories are admitted at all, | home package_archive.rs:89 |
| 45 | //! and the package bounds are enforced against running counts as entries are | home package_archive.rs:313 |
| 46 | //! read rather than after they have landed. | home package_archive.rs:315 |
| 47 | //! | restates |
| 48 | //! Every entry is held to a mode, compared and never adopted. A package file's | home package_archive.rs:437 |
| 49 | //! mode is the one its manifest declaration implies. The other two entries have | home manifest.rs:112 |
| 50 | //! no declaration to be held to, so the format defines their mode instead: the | home package_archive.rs:434 |
| 51 | //! metadata entry, and a directory entry another tar wrote — which is admitted, | home package_archive.rs:351 |
| 52 | //! because a repack by ordinary tools should still read, and contributes | home package_archive.rs:22 |
| 53 | //! nothing, because a package's directories are created by the publication from | home package_archive.rs:47 |
| 54 | //! its file paths. Nothing about an entry is taken on trust for being unused. | home package_archive.rs:354 |
| 55 | //! | restates |
| 56 | //! Ownership and timestamps are the deliberate exception. Packing zeroes them | home package_archive.rs:165 |
| 57 | //! so an archive is reproducible, and the read consults neither, so neither can | home package_archive.rs:166 |
| 58 | //! make the read do anything — they carry no meaning to hold them to. | home package_archive.rs:167 |
| 59 | //! | restates |
| 60 | //! The result is a value in memory: this module opens nothing, writes nothing, | home package_archive.rs:45 |
| 61 | //! and leaves the decision of where a package goes to its caller. | home commands/profile.rs:488 |
| 76 | /// Archive-root file naming the package an archive carries. | home package_archive.rs:318 |
| 79 | /// Archive-root directory every package file sits beneath. | home package_archive.rs:320 |
| 82 | /// The one archive wire this build reads and writes. | restates |
| 85 | /// Mode a directory entry must carry to be admitted. | restates |
| 86 | /// | restates |
| 87 | /// Packing writes no directory entry, but the format still defines the mode of | home package_archive.rs:38 |
| 88 | /// one it will read, because an entry property that is admitted without being | home package_archive.rs:354 |
| 89 | /// held to a definition is a property an archive gets to choose. The | home package_archive.rs:354 |
| 94 | /// Mode an archived file carries when its declaration is executable. | home manifest.rs:112 |
| 97 | /// Mode every other archived file carries. | home manifest.rs:112 |
| 100 | /// Maximum bytes the archive metadata may occupy. | restates |
| 101 | /// | restates |
| 107 | /// One tar block, the unit every header and every padded payload occupies. | home package_archive.rs:62 |
| 110 | /// Maximum number of tar entries one package archive may hold. | restates |
| 111 | /// | restates |
| 115 | /// have. That is what makes the round trip provable: pack cannot write an | home package_archive.rs:38 |
| 116 | /// archive the read refuses for holding too many entries. | home package_archive.rs:159 |
| 117 | /// | restates |
| 123 | /// Maximum bytes one package archive may occupy. | restates |
| 124 | /// | restates |
| 125 | /// Derived from what the package model actually bounds, so an archive this | home package_archive.rs:55 |
| 126 | /// build produces is always under it. | home package_archive.rs:159 |
| 127 | /// | restates |
| 129 | /// by `MAX_PROFILE_PACKAGE_BYTES`. Content is bounded there directly. Paths are | home package.rs:23 |
| 145 | /// The archive metadata wire, decoded as strictly as a package manifest is. | home package_archive.rs:463 |
| 152 | /// What an archive states about the package it carries. | restates |
| 156 | /// Archive wire version. | restates |
| 158 | /// Stable identifier the packaged manifest declares. | home package_archive.rs:483 |
| 160 | /// Semantic version the packaged manifest declares. | home package_archive.rs:483 |
| 162 | /// Identity digest of the packaged content. | home package_archive.rs:319 |
| 166 | /// Why an archive could not be written or read. | restates |
| 169 | /// An entry is neither a regular file nor a directory. | restates |
| 172 | /// Entry name as the archive spells it. | home package_archive.rs:410 |
| 175 | /// An entry names an absolute path, a traversal, or another unsafe shape. | home package_archive.rs:410 |
| 178 | /// Entry name as the archive spells it. | home package_archive.rs:410 |
| 181 | /// An entry sits outside the archive layout. | restates |
| 184 | /// Entry name as the archive spells it. | home package_archive.rs:410 |
| 187 | /// One name is carried by two entries. | restates |
| 190 | /// Repeated entry name. | restates |
| 193 | /// An entry carries a mode its declaration does not. | restates |
| 199 | /// Entry name as the archive spells it. | home package_archive.rs:410 |
| 201 | /// Mode the entry carries. | restates |
| 203 | /// Mode the manifest declares for it. | home manifest.rs:112 |
| 206 | /// A required archive entry is absent. | restates |
| 209 | /// The metadata is not UTF-8. | restates |
| 212 | /// The metadata is not the recognized wire. | restates |
| 215 | /// The metadata could not be written. | restates |
| 218 | /// The archive wire has no reader in this build. | restates |
| 221 | /// Version the archive declares. | restates |
| 223 | /// Version this build reads. | restates |
| 226 | /// The metadata states something the packaged manifest contradicts. | restates |
| 232 | /// Metadata field that disagrees. | restates |
| 234 | /// Value the metadata states. | restates |
| 236 | /// Value the packaged manifest declares. | restates |
| 239 | /// The extracted content does not hash to the digest the archive carries. | restates |
| 245 | /// Digest the archive carries. | restates |
| 247 | /// Digest recomputed from the extracted content. | restates |
| 250 | /// The archive is larger than a package archive may be. | restates |
| 253 | /// Observed size. | restates |
| 255 | /// Maximum supported size. | restates |
| 258 | /// The archive metadata is larger than four scalars can be. | home package_archive.rs:31 |
| 263 | /// Observed size. | restates |
| 265 | /// Maximum supported size. | restates |
| 268 | /// The archive holds more entries than a package archive may. | restates |
| 271 | /// Maximum supported entry count. | restates |
| 274 | /// The archived content is not a valid package. | restates |
| 277 | /// The archive could not be walked. | restates |
| 282 | /// Build the portable archive carrying `package`. | restates |
| 283 | /// | restates |
| 289 | /// The archive carries the metadata entry and one entry per package file, so | home package_archive.rs:38 |
| 290 | /// its entry count is the package's file count plus one whatever shape the | home package_archive.rs:40 |
| 291 | /// package's paths have, and both bounds | home package_archive.rs:159 |
| 292 | /// ([`MAX_PROFILE_PACKAGE_ARCHIVE_ENTRIES`], | home package_archive.rs:38 |
| 293 | /// [`MAX_PROFILE_PACKAGE_ARCHIVE_BYTES`]) hold for every package the package | home package_archive.rs:55 |
| 294 | /// model accepts. | home package_archive.rs:159 |
| 338 | /// Read one archive into the package tree it carries, refusing anything the | restates |
| 339 | /// archive says about itself that its own content does not bear out. | home package_archive.rs:207 |
| 340 | /// | restates |
| 344 | /// are held against that. A returned tree is therefore a package this | home package_archive.rs:207 |
| 345 | /// repository can publish, whose identity is the one the archive claimed. | home package_archive.rs:207 |
| 347 | /// # Errors | restates |
| 349 | /// Every [`PackageArchiveError`]: an entry of an inadmissible kind, an unsafe | home package_archive.rs:89 |
| 350 | /// or unexpected entry name, a repeated entry, a mode the packaged manifest | home package_archive.rs:95 |
| 351 | /// does not declare, absent metadata, metadata that is not the recognized wire | home package_archive.rs:405 |
| 352 | /// or states a version this build does not read, content over the package | home package_archive.rs:224 |
| 353 | /// bounds, content that is not a valid package, and a digest the extracted | home package.rs:135 |
| 354 | /// content does not reproduce. | home package_archive.rs:133 |
| 365 | // The manifest is read before the tree is composed, for the same reason a | home package_archive.rs:238 |
| 366 | // capture reads it first: it is what says which sources exist and which of | home package.rs:92 |
| 367 | // them are executable, and neither answer may come from the archive. | home manifest.rs:112 |
| 385 | // What the entries carried, which is what lets the shared package | home package.rs:128 |
| 386 | // validation refuse an executable no declaration accounts for. | home package.rs:128 |
| 405 | /// The mode an archive entry carries for a file of `mode`. | restates |
| 413 | /// Append one entry under the reproducible header discipline. | restates |
| 426 | /// One archived package file as the archive carried it. | restates |
| 432 | /// Everything one archive walk admitted. | restates |
| 438 | /// What one admitted entry name addresses. | restates |
| 440 | /// The archive metadata at the archive root. | home package_archive.rs:318 |
| 442 | /// The `package/` root itself. | home package_archive.rs:304 |
| 444 | /// A package-relative path beneath `package/`. | home package_archive.rs:320 |
| 448 | /// Classify one validated entry name against the archive layout. | restates |
| 461 | /// Walk one archive, admitting what the layout allows and refusing the rest. | restates |
| 462 | /// | restates |
| 493 | // Packing writes no directory entry, and one another tar wrote | home package_archive.rs:38 |
| 494 | // contributes nothing: a package's directories are created by the | home package_archive.rs:45 |
| 495 | // publication from its file paths. It is admitted so a repack by | home package_archive.rs:47 |
| 496 | // ordinary tools still reads, and held to its name and to the mode | home package_archive.rs:22 |
| 497 | // the format defines, because nothing about an entry is taken on | home package_archive.rs:354 |
| 498 | // trust for being unused. | home package_archive.rs:354 |
| 545 | // An admissible kind at a name the layout does not place it at: | restates |
| 546 | // content outside `package/`, or the metadata name carried by a | home package_archive.rs:350 |
| 547 | // directory. | restates |
| 561 | /// The name one entry carries, refused unless it is a safe relative path. | home package_archive.rs:410 |
| 562 | /// | restates |
| 586 | /// Hold one entry to the mode defined for it. | restates |
| 587 | /// | restates |
| 590 | /// (`@/inv/convention-convergence`). No route admits a mode without reaching | home package_archive.rs:433 |
| 591 | /// here. | home package_archive.rs:433 |
| 603 | /// Hold a partially extracted package against the bounds the package model | home package_archive.rs:313 |
| 604 | /// imposes, so the walk stops at the bound rather than after it. | home package_archive.rs:313 |
| 619 | /// Decode the archive metadata through the same strict discipline a manifest is | restore at package_archive.rs:463 |
| 620 | /// decoded with: unknown fields are refused rather than ignored. | restore at package_archive.rs:464 |
| 628 | /// Hold what the archive states about its package against what the package | home package_archive.rs:207 |
| 629 | /// itself declares and hashes to. | home package_archive.rs:207 |
| 665 | /// One archive entry as a test states it, so a test can hand over exactly | restates |
| 666 | /// the archive an adversary would. | restates |
| 675 | /// The checked-in fixture package: a nested source, a declared-executable | home package_archive.rs:633 |
| 676 | /// asset, and a managed region, so one package exercises files, directories | restates |
| 677 | /// and both modes. | restates |
| 685 | /// Read one archive back into the entries it holds. | restates |
| 708 | /// Build one archive from stated entries under the same header discipline | restates |
| 709 | /// the production writer uses, so a rebuilt archive differs from a packed | home package_archive.rs:572 |
| 710 | /// one only where the test says it does. | home package_archive.rs:572 |
| 711 | /// | restates |
| 716 | /// never tested. Every name here fits the header field, so no long-name | restates |
| 717 | /// extension is involved. | restates |
| 741 | /// The refusal one perturbation of the fixture archive produces. | restates |
| 742 | /// | restates |
| 755 | /// One entry of the packed fixture, by the name the archive gives it. | restates |
| 763 | /// An archive is a function of the package it carries, not of the directory | home package_archive.rs:154 |
| 764 | /// it was read from or the run that wrote it. | home package_archive.rs:154 |
| 788 | /// What the archive states about its package is what a read recomputes from | restates |
| 789 | /// the content, down to the bytes and the mode of every file. | restates |
| 828 | /// Content that does not reproduce the digest the archive carries is | home package_archive.rs:213 |
| 829 | /// refused, which is what detects an archive damaged in transit. | home package_archive.rs:213 |
| 844 | /// An entry naming a path outside the package directory is refused before | home package_archive.rs:410 |
| 845 | /// any of it is admitted, whichever escape it attempts. | home package_archive.rs:413 |
| 870 | /// A safe relative name the archive layout does not place anything at is | restates |
| 871 | /// refused rather than extracted somewhere plausible. | home package_archive.rs:219 |
| 890 | /// Only regular files and directories are admitted; every other tar entry | restates |
| 891 | /// kind is refused outright rather than interpreted. | restates |
| 916 | /// A mode is compared against what the manifest declares rather than | home package_archive.rs:437 |
| 917 | /// adopted, in both directions: an entry claiming a permission no | restates |
| 918 | /// declaration carries, and one dropping the permission a declaration does. | restates |
| 934 | /// What the archive says about which package it carries must be what the | restates |
| 935 | /// packaged manifest declares. | restates |
| 956 | /// An archive of a wire this build does not read is refused rather than | restates |
| 957 | /// read as the wire it happens to resemble. | home package_archive.rs:224 |
| 974 | /// An archive that states nothing about the package it carries is refused; | restates |
| 975 | /// there is no route that reads content without a statement to hold it | home package_archive.rs:405 |
| 976 | /// against. | home package_archive.rs:405 |
| 988 | /// One name carried twice is refused rather than resolved to whichever | restates |
| 989 | /// entry the walk happened to see last. | restates |
| 1006 | /// Which refusal comes back is what says *when* the bound was applied. A | home package_archive.rs:810 |
| 1007 | /// bound applied to running counts stops at the oversized content and | home package_archive.rs:313 |
| 1008 | /// reports the budget; a bound applied to the whole extraction afterwards | home package_archive.rs:810 |
| 1009 | /// would walk on and report this entry instead — which is the difference | home package_archive.rs:810 |
| 1010 | /// between refusing a size bomb and holding one first. | home package_archive.rs:313 |
| 1020 | /// The package's own file bound stops the walk where it is exceeded. | restates |
| 1044 | /// The package's own byte bound stops the walk before the bytes past it are | home package_archive.rs:313 |
| 1045 | /// held, so an oversized archive is not a memory-exhaustion primitive. | home package_archive.rs:313 |
| 1067 | /// Packing never writes a directory entry: an archive carries the metadata | home package_archive.rs:38 |
| 1068 | /// and one entry per package file, whatever shape the package's paths have. | home package_archive.rs:38 |
| 1069 | /// | restates |
| 1070 | /// This is what makes the entry bound provable rather than assumed. The | home package_archive.rs:38 |
| 1071 | /// fixture nests one of its sources two directories deep, so an archive | restates |
| 1072 | /// that described its directories would have entries to show for them. | restates |
| 1098 | /// The two entries no manifest declaration covers are held to the mode the | home package_archive.rs:433 |
| 1099 | /// format defines for them: its own metadata entry, and a directory entry | home package_archive.rs:351 |
| 1100 | /// another tar wrote. | home package_archive.rs:354 |
| 1101 | /// | restates |
| 1102 | /// The positive case is what the definition buys — a repack by ordinary | home package_archive.rs:22 |
| 1103 | /// tools writes conventional directory modes and still reads — and the | home package_archive.rs:23 |
| 1104 | /// negative cases are what it refuses. | restates |
| 1147 | /// Every package the model accepts packs into an archive the read accepts. | home package_archive.rs:159 |
| 1148 | /// | restates |
| 1149 | /// The bounds are the thing under test, so the package is the worst case | home test_utils.rs:1580 |
| 1150 | /// the model permits — file count at the maximum, size at the budget, and | home test_utils.rs:1584 |
| 1151 | /// every source path too long for a tar header field, so each file also | home test_utils.rs:1588 |
| 1152 | /// costs a long-name entry. Asserting against the constants rather than | home test_utils.rs:1588 |
| 1153 | /// against measured numbers is what keeps this test tracking the bounds if | restates |
| 1154 | /// they ever move. | restates |
| 1193 | /// A file larger than a package archive may be is refused before it is | home package_archive.rs:326 |
| 1194 | /// parsed at all, so an enormous file handed over as an archive is not a | home package_archive.rs:326 |
| 1195 | /// memory-exhaustion primitive either. | home commands/profile.rs:445 |
| 1208 | /// The metadata is four scalars; an entry claiming to be far more than that | home package_archive.rs:31 |
| 1209 | /// is refused rather than held. | home package_archive.rs:31 |
| 1223 | /// Metadata that is not the recognized wire is refused rather than read | restates |
| 1224 | /// past to whatever fields it happens to carry. | home package_archive.rs:463 |
| 1249 | /// Content the packaged manifest does not declare is refused by the same | home package.rs:135 |
| 1250 | /// package validation every other route runs, so an archive cannot smuggle | home package.rs:128 |
| 1251 | /// a file into a package that does not declare it. | home package.rs:137 |

## Edits

Deletion locations use dispatch numbering. Eleven entries are sentence deletions on retained lines, as shown by their arrows in Part A. Restoration locations use final numbering.

```text
deleted L2
deleted L3
deleted L4
deleted L5
deleted L6
deleted L27
deleted L28
deleted L29
deleted L30
deleted L31
deleted L40
deleted L41
deleted L49
deleted L50
deleted L54
deleted L55
deleted L56
deleted L60
deleted L68
deleted L71
deleted L72
deleted L73
deleted L74
deleted L75
deleted L77
deleted L102
deleted L104
deleted L106
deleted L108
deleted L116
deleted L125
deleted L134
deleted L136
deleted L150
deleted L158
deleted L160
deleted L162
deleted L170
deleted L172
deleted L245
deleted L246
deleted L248
deleted L257
deleted L258
deleted L259
deleted L260
deleted L261
deleted L262
deleted L263
deleted L264
deleted L265
deleted L276
deleted L277
deleted L278
deleted L296
deleted L297
deleted L370
deleted L371
deleted L376
deleted L377
deleted L378
deleted L379
deleted L380
deleted L407
deleted L408
deleted L409
deleted L410
deleted L470
deleted L471
deleted L497
deleted L498
deleted L500
deleted L501
deleted L513
deleted L514
restored /// Decode the archive metadata through the same strict discipline a manifest is at L463
restored /// decoded with: unknown fields are refused rather than ignored. at L464
deleted L571
deleted L572
deleted L610
deleted L611
deleted L612
deleted L613
deleted L618
deleted L619
deleted L643
deleted L644
deleted L883
deleted L884
deleted L885
deleted L886
deleted L887
deleted L920
deleted L921
deleted L943
deleted L944
deleted L945
deleted L1013
deleted L1014
deleted L1015
deleted L1016
deleted L1017
deleted L1018
deleted L1057
deleted L1058
deleted L1059
```

Whole-line counts relative to dispatch, with 109 comment lines in the final file.

**kept: 107, deleted: 93, restored: 2**

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 60 | The result is a value in memory: this module opens nothing, writes nothing, and leaves the decision of where a package goes to its caller. | Sets the module’s side-effect boundary and assigns publication to its caller; that boundary is no longer stated in the working tree. | `package_archive` module |

LOST: 1

## Verbatim restorations applied

restored at L3
restored: 1

## Lead adjudication

- Lead: the restored side-effect sentence made the overview two paragraphs; the separating `//!` line was removed so the overview is one paragraph (words unchanged). The deleted sentence "Content is bounded there directly." on the archive-entries bound was restored verbatim.
