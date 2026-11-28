# crates/jit/src/repository_state/image.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Audited image.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-repository-state-image/crates/jit/src/repository_state/image.rs`). The `line` column uses the file at audit start. The `home` column uses final line numbers. `git diff --check` passed, and a byte comparison confirmed that all non-comment bytes and the protected `FileMode` rustdoc match `c99fc88ee`.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---:|---|---|---|---|
| 1 | //! Closed repository images, bounded capture declarations, and exact deltas. | keep | orientation | — |
| 12 | /// Platform-neutral file mode. | keep | excluded | — |
| 28 | /// Non-executable ordinary file. | keep | excluded | — |
| 30 | /// Executable ordinary file. | keep | excluded | — |
| 34 | /// Exact identity of captured content or an occupant. | delete | restates | restates |
| 37 | /// Boundary-acquired no-follow object identity. | keep | contract | — |
| 39 | /// SHA-256 of exact bytes or stable occupant metadata. | keep | contract | — |
| 41 | /// Exact byte count where applicable. | keep | contract | — |
| 108 | /// Exact bytes paired with the content identity derived from them. | delete | duplicate | image.rs:107 |
| 109 | /// | delete | duplicate | image.rs:107 |
| 110 | /// The identity is derived from the bytes on first use, so it can never | keep | rationale | — |
| 111 | /// disagree with them and a capture nobody asks the identity of never hashes | keep | rationale | — |
| 112 | /// its bytes. It serializes as its identity alone. | keep | contract | — |
| 121 | /// `bytes` under the boundary-provided `object` identity. | delete | restates | restates |
| 156 | /// Bytes at the end of a file a [`ReadMode::Tail`] capture keeps at least. | keep | contract | — |
| 157 | /// | delete | restates | restates |
| 158 | /// A byte window rather than the last complete line: the event log can end in a | delete | duplicate | image.rs:158 |
| 159 | /// uncommitted, unterminated line, so its end is not a line boundary. | delete | duplicate | image.rs:159 |
| 162 | /// A file's exact length with its last `min(length, window)` bytes, reaching | keep | contract | — |
| 163 | /// back to the newline before the final line when that line starts earlier. | keep | contract | — |
| 164 | /// | keep | contract | — |
| 165 | /// `length` is the file's exact byte count and may include an uncommitted final | keep | contract | — |
| 166 | /// line. The tail holds that line whole, so [`final_line`](Self::final_line) | keep | contract | — |
| 167 | /// determines the log's committed length: the end of its last | keep | contract | — |
| 168 | /// newline-terminated line, where event appends are positioned. The tail is | keep | contract | — |
| 169 | /// bounded by the final line, never by the file's history. | keep | rationale | — |
| 190 | /// The tail of a file `length` bytes long, through `read(start, len)`: | keep | contract | — |
| 191 | /// the last window, then earlier windows until one holds the newline | keep | contract | — |
| 192 | /// before the final line, kept from that newline on. | keep | contract | — |
| 211 | /// A boundary reading of a file `length` bytes long ending in `tail`. | delete | restates | restates |
| 212 | /// | delete | restates | restates |
| 213 | /// # Errors | keep | contract | — |
| 214 | /// | keep | contract | — |
| 215 | /// [`CaptureError::InvalidTail`] unless `tail` holds the last | keep | contract | — |
| 216 | /// `min(length, window)` bytes, or a longer suffix that is the whole file | keep | contract | — |
| 217 | /// or begins at the newline before a final line it holds whole. | keep | contract | — |
| 238 | /// The bytes after the file's last newline, or `None` when the tail holds | keep | contract | — |
| 239 | /// only part of that line. | keep | contract | — |
| 248 | /// One exact captured path state, including typed absence. | delete | restates | restates |
| 252 | /// An ordinary file and its exact bytes. | delete | restates | restates |
| 261 | /// An ordinary file read as its length and tail ([`ReadMode::Tail`]). | keep | contract | — |
| 266 | /// An ordinary file read as its kind alone ([`ReadMode::Kind`]). | delete | duplicate | image.rs:509 |
| 270 | /// A symbolic link, never followed. | keep | contract | — |
| 272 | /// Exact link payload and its identity. | keep | contract | — |
| 276 | /// An occupant unsafe for semantic mutation. | keep | contract | — |
| 285 | /// Exact identity when an occupant exists and was read whole. | keep | contract | — |
| 296 | /// Semantic kind of a repository target captured at a working-tree or pinned | keep | contract | — |
| 297 | /// revision boundary. | keep | contract | — |
| 301 | /// An ordinary file with readable bytes. | delete | restates | restates |
| 303 | /// A directory navigation target. | delete | restates | restates |
| 305 | /// No target exists at the named version. | delete | restates | restates |
| 307 | /// A present target which is not an ordinary file or directory. | keep | contract | — |
| 330 | /// Child names of one complete non-recursive directory listing; an absent | keep | contract | — |
| 331 | /// directory lists none. | keep | contract | — |
| 337 | /// A listing of `names`, each of which must be one path component. | keep | contract | — |
| 351 | /// Origin class for immutable pinned-document evidence. | delete | restates | restates |
| 355 | /// A Git object database entry. | delete | restates | restates |
| 357 | /// Git was unavailable at the boundary. | delete | restates | restates |
| 361 | /// Boundary-acquired pinned document or asset evidence. | keep | contract | — |
| 364 | /// Requested symbolic or object revision. | keep | contract | — |
| 366 | /// Requested repository-relative path. | keep | contract | — |
| 369 | /// Semantic kind of the target at the requested revision. | delete | restates | restates |
| 371 | /// Canonical commit OID when available. | delete | duplicate | image.rs:410 |
| 373 | /// Git object OID when the target is present. | delete | duplicate | image.rs:415 |
| 375 | /// Exact object/content identity, including SHA-256 and byte size. | delete | duplicate | image.rs:38 |
| 377 | /// Exact bytes when present; serialization carries `identity` alone. | keep | contract | — |
| 380 | /// Stable absence/unavailable reason. | delete | duplicate | image.rs:420 |
| 385 | /// Construct and validate boundary evidence for one pinned request. | delete | restates | restates |
| 416 | /// Whether the requested target is an ordinary file at its named revision. | keep | contract | — |
| 417 | /// | keep | contract | — |
| 418 | /// Directory and unsupported targets are present but intentionally return | keep | contract | — |
| 419 | /// `false`; inspect [`target_kind`](Self::target_kind) when that distinction | keep | contract | — |
| 420 | /// matters. | keep | contract | — |
| 433 | /// Canonical commit OID when Git resolved the requested revision. | keep | contract | — |
| 438 | /// Git object OID when the target is present at the resolved commit. | keep | contract | — |
| 443 | /// The stable Git-unavailable/not-found/read-failed reason, when the target | keep | contract | — |
| 444 | /// could not be captured as a present typed object. | keep | contract | — |
| 449 | /// Require that this evidence answers `request`. The payload needs no | keep / delete sentence | rationale / restates | restates |
| 450 | /// revalidation: [`new`](Self::new) is the only constructor and validates it. | keep | rationale | — |
| 477 | // A kind-only request's file carries no bytes to identify. | delete | duplicate | image.rs:510 |
| 507 | /// A capture grows on its own in exactly one place — | keep | invariant | — |
| 508 | /// expanding a complete listing names children the declaration did not — and | keep | invariant | — |
| 509 | /// both dimensions that bound it are here: `max_listings` bounds how many | keep | rationale | — |
| 510 | /// listings may be requested, and `max_bytes` charges every listed child's name | keep | rationale | — |
| 511 | /// alongside the bytes read, so a directory cannot expand a capture for free. | keep | rationale | — |
| 512 | /// `max_depth` bounds the shape of every path, which bounds the ancestor | keep | rationale | — |
| 513 | /// closure a caller building one path at a time can reach. | keep | rationale | — |
| 514 | /// | keep | invariant | — |
| 515 | /// There is deliberately no bound on how many exact paths a caller may declare. | keep | invariant | — |
| 516 | /// A declared path is not growth: it is one thing the caller decided to read, | keep | rationale | — |
| 517 | /// and the number of them is bounded by whatever the caller derives its | keep | rationale | — |
| 518 | /// declaration from — for the one declaration that arrives from outside the | keep | rationale | — |
| 519 | /// repository, the profile package model's own file-count and byte bounds. A | keep / delete sentence | rationale / history | history |
| 520 | /// budget here would restate that bound as a number this type cannot derive, | delete | history | history |
| 521 | /// which is how a capture came to refuse a package the model accepts. | delete | history | history |
| 526 | /// Maximum root-relative depth. | keep | contract | — |
| 530 | /// How much of an ordinary file a capture reads. | keep | contract | — |
| 534 | /// The exact length and the last [`EVENT_LOG_TAIL_WINDOW`] bytes, reaching | delete | duplicate | image.rs:155 |
| 535 | /// back to the final line's start, as an [`EventLogTail`] that determines | delete | duplicate | image.rs:156 |
| 536 | /// the committed length where an event append is positioned. | delete | duplicate | image.rs:160 |
| 538 | /// The target's kind alone: a working-tree file captures as | keep | contract | — |
| 539 | /// [`RepositoryEntry::FileKind`], and pinned file evidence carries no bytes. | keep | contract | — |
| 543 | /// Normalized capture request: exact paths with their read modes, listings, | delete | restates | restates |
| 544 | /// and evidence requests. | delete | restates | restates |
| 548 | /// The paths read as [`ReadMode::Tail`]. | delete | restates | restates |
| 550 | /// The paths read as [`ReadMode::Kind`]; every other path is read whole. | delete | restates | restates |
| 554 | /// The pinned requests read as [`ReadMode::Kind`]; every other is read whole. | delete | duplicate | image.rs:616 |
| 560 | /// Request `paths` whole, within `budget`; the event log requires | delete | duplicate | image.rs:543 |
| 561 | /// [`discover_tail`](Self::discover_tail). | delete | duplicate | image.rs:544 |
| 579 | /// Add paths to read whole; a path requested as a tail or kind is read | keep | contract | — |
| 580 | /// whole instead. The event log requires [`discover_tail`](Self::discover_tail) | keep | contract | — |
| 612 | /// Add paths to read as their kind alone; an already requested path keeps | keep | contract | — |
| 613 | /// its read mode. | keep | contract | — |
| 632 | /// Require a complete non-recursive listing. | delete | duplicate | image.rs:316 |
| 637 | /// Require complete non-recursive listings, validating the declaration once | keep | contract | — |
| 638 | /// for the whole batch. | keep | contract | — |
| 653 | /// Require immutable pinned evidence with its bytes; a request read as its | keep | contract | — |
| 654 | /// kind is read whole instead. | keep | contract | — |
| 655 | /// | keep | rationale | — |
| 656 | /// A pinned request constrains nothing else in the declaration, so only | keep | rationale | — |
| 657 | /// the new request is validated. Revalidating the whole declaration per | keep / delete sentence | rationale / history | history |
| 658 | /// request would make a capture quadratic in its pinned-request count. | delete | history | history |
| 671 | /// Require immutable pinned evidence of the target's kind alone, unless the | keep | contract | — |
| 672 | /// request is already read whole. | keep | contract | — |
| 686 | /// Every exact path in canonical order. | keep | contract | — |
| 725 | /// Raise each bound to at least the one `budget` sets. | keep | contract | — |
| 768 | /// Reads an earlier capture made, keyed as in a [`RepositoryImage`]. | delete | restates | restates |
| 776 | /// Identity minted when a capture closes; clones of an image share it. | keep | invariant | — |
| 801 | /// Complete immutable repository image consumed by pure producers. | delete | duplicate | mod.rs:3 |
| 802 | /// | delete | restates | restates |
| 803 | /// Clones share the captured data and the token. Equality compares the | keep | invariant | — |
| 804 | /// captured data only; a session recognises its own image by `ImageToken`. | keep | invariant | — |
| 805 | /// Declaration parses come from the memo of the command that captured the image | delete | duplicate | repository_state_store.rs:406 |
| 838 | /// Close a capture only when every requested path/listing/evidence is | keep | contract | — |
| 839 | /// present; its declarations parse through `declarations`. | keep | contract | — |
| 975 | /// Every complete directory listing in canonical order. | delete | restates | restates |
| 980 | /// The `*.toml` files `directory`'s captured listing names, in name order; | keep | contract | — |
| 981 | /// an occupant other than a directory is refused as | keep | contract | — |
| 982 | /// [`CaptureError::NotADirectory`], and an absent directory lists nothing. | keep | contract | — |
| 1009 | /// Read an exactly captured entry; uncaptured reads are always errors. | keep | contract | — |
| 1021 | /// Read an ordinary file's exact bytes; only an absent entry returns `None`. | keep | contract | — |
| 1036 | /// Every boundary-acquired pinned-document evidence, keyed by | keep | contract | — |
| 1037 | /// `(requested revision, requested path)`. | keep | contract | — |
| 1042 | /// What this image read that `spec` requests the same way, for a capture | delete | duplicate | repository_state_store.rs:259 |
| 1043 | /// of `spec` to keep rather than read again. | delete | duplicate | repository_state_store.rs:260 |
| 1160 | /// Stable ownership identity for a target claim. | delete | restates | restates |
| 1163 | /// Canonical target. | delete | duplicate | image.rs:1124 |
| 1165 | /// Stable producer/owner identity. | keep | contract | — |
| 1170 | /// Construct one canonical, non-anonymous ownership claim. | keep | contract | — |
| 1193 | /// Exact expected preimage for a delta action. | delete | restates | restates |
| 1194 | /// | delete | restates | restates |
| 1195 | /// A later publication boundary verifies this | delete | duplicate | repository_state_store.rs:1742 |
| 1196 | /// preimage against the live occupant before applying the action. | delete | duplicate | repository_state_store.rs:1753 |
| 1199 | /// Path must remain absent. | delete | restates | restates |
| 1201 | /// An ordinary file with exact identity and mode. | delete | restates | restates |
| 1206 | /// An ordinary file with exact length, tail, and mode. | delete | restates | restates |
| 1211 | /// An ordinary file known by its kind and mode alone, which no action | keep | contract | — |
| 1212 | /// may write over. | keep | contract | — |
| 1220 | /// A symbolic link with exact payload, never followed. | delete | duplicate | image.rs:258 |
| 1222 | /// Exact link identity. | delete | restates | restates |
| 1224 | /// Exact link payload. | delete | duplicate | image.rs:260 |
| 1228 | /// An occupant unsafe for semantic mutation. | delete | duplicate | image.rs:264 |
| 1270 | /// Exact identity when the preimage expects an occupant read whole. | delete | duplicate | image.rs:274 |
| 1302 | /// Create an absent directory. | keep | contract | — |
| 1308 | /// Create or replace an ordinary file. | keep | contract | — |
| 1313 | /// Exact bytes to publish; serialization carries their digest. | delete | duplicate | image.rs:1497 |
| 1318 | /// Change only an ordinary file's mode. | keep | contract | — |
| 1330 | /// Write `bytes` into the event log at `offset`, the committed length its | delete | duplicate | redo_record.rs:38 |
| 1331 | /// capture read. | delete | duplicate | redo_record.rs:38 |
| 1415 | /// Canonical target path. | delete | restates | restates |
| 1436 | /// Exact preimage required immediately before publication. | delete | duplicate | repository_state_store.rs:1753 |
| 1448 | /// Sorted, duplicate-free exact repository delta. | keep | invariant | — |
| 1455 | /// Normalize actions and reject duplicate canonical targets. | keep | contract | — |
| 1475 | /// Reject any two actions whose captured preimages carry one physical identity | keep | contract | — |
| 1476 | /// at distinct canonical paths — a hard-link alias. Mutating either target | keep | contract | — |
| 1477 | /// would silently mutate the other, breaking virtual-to-physical injectivity; | keep | rationale | — |
| 1478 | /// canonical-path uniqueness alone does not catch it, since two distinct paths | keep | rationale | — |
| 1479 | /// (across roots, or within one root) can name one inode. | keep | rationale | — |
| 1480 | /// | delete | restates | restates |
| 1481 | /// Pure: it compares only identities already captured at the boundary (the | delete | duplicate | mod.rs:5 |
| 1482 | /// no-follow object identity — `dev:ino`), never touching the filesystem. | delete | duplicate | image.rs:36 |
| 1483 | /// Equal captured identities mean one inode, so a distinct file with | delete | duplicate | image.rs:1412 |
| 1484 | /// identical content — a distinct inode, distinct object — | delete | duplicate | image.rs:1412 |
| 1485 | /// is correctly not flagged. An `Absent` preimage carries no identity and thus | delete | duplicate | image.rs:274 |
| 1486 | /// cannot collide: two not-yet-created targets cannot share physical storage. | delete | duplicate | image.rs:274 |
| 1487 | /// A hard link introduced only after capture is a distinct, second-layer | delete | duplicate | repository_state_store.rs:1753 |
| 1488 | /// concern: it changes a captured identity and is rejected by the held-session | delete | duplicate | repository_state_store.rs:1753 |
| 1489 | /// pre-commit write-set check as a retryable conflict. | delete | duplicate | repository_state_store.rs:1753 |
| 1509 | /// The actions replacing, changing or removing a file: everything but | delete | restates | restates |
| 1510 | /// directory creation and the event-log append, which keeps every prior line. | delete | duplicate | image.rs:160 |
| 1572 | /// Serialize bytes as their SHA-256 digest and length, so a serialized delta | keep | contract | — |
| 1573 | /// commits to written content without encoding it byte by byte. | keep | rationale | — |
| 1926 | // A tail's read-back to its final line's start counts like any read. | delete | duplicate | image.rs:487 |
| 2135 | /// Requesting a listing is what a caller is bounded on, and the refusal | delete | duplicate | image.rs:600 |
| 2136 | /// arrives at declaration time rather than after the reads it would drive. | delete | duplicate | image.rs:601 |
| 2391 | // A file hard-linked into both roots captures ONE physical identity at two | delete | restates | restates |
| 2392 | // canonical paths; the cross-root pair is rejected. | delete | restates | restates |
| 2412 | // Two distinct canonical paths in ONE root can also name one inode; the | delete | duplicate | image.rs:1415 |
| 2413 | // same-root case is reachable (path uniqueness does not preclude a hard | delete | duplicate | image.rs:1415 |
| 2414 | // link) and is equally rejected. | delete | restates | restates |
| 2434 | // Distinct physical identities (distinct inodes) pass even across roots. | delete | restates | restates |
| 2453 | // Absent preimages carry no physical identity and never collide. | delete | duplicate | image.rs:274 |

## Part B

The `old line` column uses `c99fc88ee`. The table includes the prior deletions restored during this audit and every deletion in the resulting diff.

| old line | text (first 80 chars) | verdict |
|---:|---|---|
| 34 | /// Exact identity of captured content or an occupant. | restates |
| 46 | /// Derive a content identity from boundary-provided object identity and bytes. | restates |
| 61 | /// Stable boundary object identity. | home image.rs:36 |
| 66 | /// Lowercase SHA-256 digest. | home image.rs:80 |
| 71 | /// Exact captured byte size. | restates |
| 112 | /// Exact bytes paired with the content identity derived from them. | home image.rs:107 |
| 113 | /// | home image.rs:107 |
| 125 | /// `bytes` under the boundary-provided `object` identity. | restates |
| 136 | /// Identity derived from [`Self::bytes`]. | home image.rs:107 |
| 142 | /// Exact captured bytes. | restates |
| 163 | /// | restates |
| 164 | /// A byte window rather than the last complete line: the event log can end in a | home image.rs:158 |
| 165 | /// uncommitted, unterminated line, so its end is not a line boundary. | home image.rs:159 |
| 183 | /// The length and tail of `bytes`. | restates |
| 218 | /// A boundary reading of a file `length` bytes long ending in `tail`. | restates |
| 219 | /// | restates |
| 237 | /// The file's exact byte length. | restates |
| 242 | /// The file's last bytes, as [`EventLogTail`] bounds them. | home image.rs:155 |
| 257 | /// One exact captured path state, including typed absence. | restates |
| 260 | /// The captured path was absent. | restates |
| 262 | /// An ordinary file and its exact bytes. | restates |
| 264 | /// Exact bytes and their identity. | home image.rs:107 |
| 266 | /// Normalized mode. | restates |
| 269 | /// A directory occupant. | restates |
| 271 | /// Exact directory identity. | restates |
| 273 | /// Normalized directory mode. | restates |
| 278 | /// Exact length and bounded tail. | restates |
| 280 | /// Normalized mode. | restates |
| 283 | /// An ordinary file read as its kind alone ([`ReadMode::Kind`]). | home image.rs:509 |
| 285 | /// Normalized mode. | restates |
| 292 | /// Normalized link mode. | restates |
| 297 | /// Exact occupant identity. | restates |
| 299 | /// Stable diagnostic. | restore |
| 301 | /// Normalized occupant mode. | restates |
| 323 | /// An ordinary file with readable bytes. | restates |
| 325 | /// A directory navigation target. | restates |
| 327 | /// No target exists at the named version. | restates |
| 334 | /// Classify a captured working-tree entry without filesystem I/O. | home mod.rs:5 |
| 348 | /// Whether the target is an ordinary file. | restates |
| 370 | /// Sorted child names. | restates |
| 376 | /// Origin class for immutable pinned-document evidence. | restates |
| 380 | /// A Git object database entry. | restates |
| 382 | /// Git was unavailable at the boundary. | restates |
| 393 | /// Evidence source class. | restates |
| 395 | /// Semantic kind of the target at the requested revision. | restates |
| 397 | /// Canonical commit OID when available. | home image.rs:410 |
| 399 | /// Git object OID when the target is present. | home image.rs:415 |
| 401 | /// Exact object/content identity, including SHA-256 and byte size. | home image.rs:38 |
| 406 | /// Stable absence/unavailable reason. | home image.rs:420 |
| 411 | /// Construct and validate boundary evidence for one pinned request. | restates |
| 451 | /// Semantic kind captured for the named target at its requested revision. | restates |
| 456 | /// The exact captured bytes at the requested revision, when present. | restates |
| 477 | /// Require that this evidence answers `request`. The payload needs no | restates |
| 505 | // A kind-only request's file carries no bytes to identify. | home image.rs:510 |
| 535 | /// Explicit bounds for one capture. | restates |
| 536 | /// | restates |
| 537 | /// Each dimension bounds something a capture can be asked for without anyone | home image.rs:483 |
| 538 | /// having declared it. A capture grows on its own in exactly one place — | home image.rs:483 |
| 550 | /// repository, the profile package model's own file-count and byte bounds. A | history |
| 551 | /// budget here would restate that bound as a number this type cannot derive, | history |
| 552 | /// which is how a capture came to refuse a package the model accepts. | history |
| 555 | /// Maximum complete listings. | home image.rs:485 |
| 557 | /// Maximum combined captured bytes, counting every listed child's name. | home image.rs:486 |
| 566 | /// Every byte. | restates |
| 568 | /// The exact length and the last [`EVENT_LOG_TAIL_WINDOW`] bytes, reaching | home image.rs:155 |
| 569 | /// back to the final line's start, as an [`EventLogTail`] that determines | home image.rs:156 |
| 570 | /// the committed length where an event append is positioned. | home image.rs:160 |
| 577 | /// Normalized capture request: exact paths with their read modes, listings, | restates |
| 578 | /// and evidence requests. | restates |
| 582 | /// The paths read as [`ReadMode::Tail`]. | restates |
| 584 | /// The paths read as [`ReadMode::Kind`]; every other path is read whole. | restates |
| 588 | /// The pinned requests read as [`ReadMode::Kind`]; every other is read whole. | home image.rs:616 |
| 594 | /// Request `paths` whole, within `budget`; the event log requires | home image.rs:543 |
| 595 | /// [`discover_tail`](Self::discover_tail). | home image.rs:544 |
| 636 | /// Request a path's length and tail. | home image.rs:155 |
| 667 | /// Require a complete non-recursive listing. | home image.rs:316 |
| 692 | /// the new request is validated. Revalidating the whole declaration per | history |
| 693 | /// request would make a capture quadratic in its pinned-request count. | history |
| 726 | /// How `path` is read, when it is requested. | restates |
| 739 | /// Every complete-listing request. | restates |
| 744 | /// Every immutable pinned-document request. | restates |
| 749 | /// How the pinned `request` is read, [`ReadMode::Whole`] or | home image.rs:616 |
| 750 | /// [`ReadMode::Kind`], when it is requested. | home image.rs:633 |
| 761 | /// Capture bounds. | restates |
| 809 | /// Reads an earlier capture made, keyed as in a [`RepositoryImage`]. | restates |
| 842 | /// Complete immutable repository image consumed by pure producers. | home mod.rs:3 |
| 843 | /// | restates |
| 846 | /// Declaration parses come from the memo of the command that captured the image | home repository_state_store.rs:406 |
| 939 | // Expanding a listing is the one way a capture grows beyond what was | home image.rs:483 |
| 940 | // declared, so every child it names is held to the depth budget and | home image.rs:488 |
| 941 | // charged its name to the byte budget. | home image.rs:486 |
| 995 | /// The memo this image's declaration parses come from. | home repository_state_store.rs:406 |
| 1004 | /// Whether both images hold the same captured data allocation. | restore |
| 1009 | /// Canonical layout captured by this image. | restates |
| 1014 | /// Closed capture declaration used to build this image. | home image.rs:796 |
| 1019 | /// Every exact captured path in canonical order. | restates |
| 1024 | /// Every complete directory listing in canonical order. | restates |
| 1091 | /// What this image read that `spec` requests the same way, for a capture | home repository_state_store.rs:259 |
| 1092 | /// of `spec` to keep rather than read again. | home repository_state_store.rs:260 |
| 1125 | // Captured bytes carry the identity derived from them at construction. | home image.rs:107 |
| 1210 | /// Stable ownership identity for a target claim. | restates |
| 1213 | /// Canonical target. | home image.rs:1124 |
| 1234 | /// Canonical target path. | home image.rs:1124 |
| 1239 | /// Stable producer owner. | home image.rs:1119 |
| 1245 | /// Exact expected preimage for a delta action. | restates |
| 1246 | /// | restates |
| 1247 | /// Mirrors the captured [`RepositoryEntry`] kinds so a preimage distinguishes a | restates |
| 1248 | /// absent path, an ordinary file (identity + mode), a directory, a symlink | restates |
| 1249 | /// (identity + payload), and an occupant unsafe for mutation — the kinds the pl | home image.rs:264 |
| 1250 | /// delta vocabulary enumerates. A later publication boundary verifies this | home repository_state_store.rs:1742 |
| 1251 | /// preimage against the live occupant before applying the action. | home repository_state_store.rs:1753 |
| 1254 | /// Path must remain absent. | restates |
| 1256 | /// An ordinary file with exact identity and mode. | restates |
| 1258 | /// Exact entry identity (object, content hash, byte size). | home image.rs:38 |
| 1260 | /// Normalized file mode. | restates |
| 1263 | /// An ordinary file with exact length, tail, and mode. | restates |
| 1265 | /// Exact length and bounded tail. | restates |
| 1267 | /// Normalized file mode. | restates |
| 1273 | /// Normalized file mode. | restates |
| 1276 | /// A directory occupant. | restates |
| 1278 | /// Exact directory identity. | restates |
| 1280 | /// Normalized directory mode. | restates |
| 1283 | /// A symbolic link with exact payload, never followed. | home image.rs:258 |
| 1285 | /// Exact link identity. | restates |
| 1287 | /// Exact link payload. | home image.rs:260 |
| 1289 | /// Normalized link mode. | restates |
| 1292 | /// An occupant unsafe for semantic mutation. | home image.rs:264 |
| 1294 | /// Exact occupant identity. | restates |
| 1296 | /// Stable diagnostic. | home image.rs:267 |
| 1298 | /// Normalized occupant mode. | restates |
| 1304 | /// The expected preimage matching a captured occupant, kind for kind. | restates |
| 1338 | /// Exact identity when the preimage expects an occupant read whole. | home image.rs:274 |
| 1351 | /// Producer of an exact repository-state action. | restates |
| 1369 | /// One exact repository-state action. | restates |
| 1383 | /// Exact bytes to publish; serialization carries their digest. | home image.rs:1497 |
| 1395 | /// Delete one ordinary file. | restates |
| 1401 | /// Write `bytes` into the event log at `offset`, the committed length its | home redo_record.rs:38 |
| 1402 | /// capture read. | home redo_record.rs:38 |
| 1486 | /// Canonical target path. | restates |
| 1497 | /// Stable producer or ownership identity. | restates |
| 1508 | /// Exact preimage required immediately before publication. | home repository_state_store.rs:1753 |
| 1552 | /// | restates |
| 1553 | /// Pure: it compares only identities already captured at the boundary (the | home mod.rs:5 |
| 1554 | /// no-follow object identity — `dev:ino`), never touching the filesystem. | home image.rs:36 |
| 1555 | /// Equal captured identities mean one inode, so a distinct file with | home image.rs:1412 |
| 1556 | /// identical content — a distinct inode, distinct object — | home image.rs:1412 |
| 1557 | /// is correctly not flagged. An `Absent` preimage carries no identity and thus | home image.rs:274 |
| 1558 | /// cannot collide: two not-yet-created targets cannot share physical storage. | home image.rs:274 |
| 1559 | /// A hard link introduced only after capture is a distinct, second-layer | home repository_state_store.rs:1753 |
| 1560 | /// concern: it changes a captured identity and is rejected by the held-session | home repository_state_store.rs:1753 |
| 1561 | /// pre-commit write-set check as a retryable conflict. | home repository_state_store.rs:1753 |
| 1577 | /// Exact normalized actions. | restates |
| 1582 | /// The actions replacing, changing or removing a file: everything but | restates |
| 1583 | /// directory creation and the event-log append, which keeps every prior line. | home image.rs:160 |
| 1654 | /// Capture closure failure. | restates |
| 1707 | /// Invalid exact delta. | restates |
| 1732 | /// The bytes the delta appends to the event log, if it appends any. | restates |
| 1993 | /// The bytes a capture actually read are held to the byte budget, so a file | restates |
| 1994 | /// larger than the declaration admits refuses the whole image rather than | restates |
| 1995 | /// reaching a producer. | restates |
| 2005 | // A tail's read-back to its final line's start counts like any read. | home image.rs:487 |
| 2071 | /// A kind request never narrows a request for content: whichever order they | restates |
| 2072 | /// arrive in, the content read wins. | restates |
| 2122 | /// A kind request is answered by a file's kind alone, which costs no bytes, | restates |
| 2123 | /// and only a kind request is. | restates |
| 2218 | /// Requesting a listing is what a caller is bounded on, and the refusal | home image.rs:600 |
| 2219 | /// arrives at declaration time rather than after the reads it would drive. | home image.rs:601 |
| 2241 | /// A listing's children are bounded by what their names cost, not by how | restates |
| 2242 | /// many of them there are: a directory whose children outnumber every path | restates |
| 2243 | /// the declaration named closes when their names fit the byte budget, and is | restates |
| 2244 | /// refused only once they do not. | restates |
| 2258 | /// A listed child that is itself a requested listing root is admitted: one | restates |
| 2259 | /// path reached two ways is still one path. | restates |
| 2350 | // The preimage mirrors the captured entry kind for kind. | restates |
| 2369 | // SetMode and DeleteFile require a File preimage; a Directory preimage is | restates |
| 2370 | // rejected, so the delta vocabulary distinguishes the kinds. | restates |
| 2399 | // A File preimage is accepted. | restates |
| 2484 | // A file hard-linked into both roots captures ONE physical identity at two | restates |
| 2485 | // canonical paths; the cross-root pair is rejected. | restates |
| 2505 | // Two distinct canonical paths in ONE root can also name one inode; the | home image.rs:1415 |
| 2506 | // same-root case is reachable (path uniqueness does not preclude a hard | home image.rs:1415 |
| 2507 | // link) and is equally rejected. | restates |
| 2527 | // Distinct physical identities (distinct inodes) pass even across roots. | restates |
| 2546 | // Absent preimages carry no physical identity and never collide. | home image.rs:274 |
| 2616 | /// Growth agrees with validating the complete resulting declaration. | restates |
| 2686 | /// Captured bytes carry exactly the identity their bytes hash to. | restates |

## Edits:

Deletions use audit-start line numbers. Restorations use final line numbers. The totals count whole lines, so the three lines with sentence cuts count as kept.

```text
deleted L34
deleted L108
deleted L109
deleted L121
deleted L157
deleted L158
deleted L159
deleted L211
deleted L212
deleted L248
deleted L252
deleted L266
deleted L301
deleted L303
deleted L305
deleted L351
deleted L355
deleted L357
deleted L369
deleted L371
deleted L373
deleted L375
deleted L380
deleted L385
deleted L449 (sentence)
deleted L477
deleted L519 (sentence starts here)
deleted L520
deleted L521
deleted L534
deleted L535
deleted L536
deleted L543
deleted L544
deleted L548
deleted L550
deleted L554
deleted L560
deleted L561
deleted L632
deleted L657 (sentence starts here)
deleted L658
deleted L768
deleted L801
deleted L802
deleted L805
deleted L975
deleted L1042
deleted L1043
deleted L1160
deleted L1163
deleted L1193
deleted L1194
deleted L1195
deleted L1196
deleted L1199
deleted L1201
deleted L1206
deleted L1220
deleted L1222
deleted L1224
deleted L1228
deleted L1270
deleted L1313
deleted L1330
deleted L1331
deleted L1415
deleted L1436
deleted L1480
deleted L1481
deleted L1482
deleted L1483
deleted L1484
deleted L1485
deleted L1486
deleted L1487
deleted L1488
deleted L1489
deleted L1509
deleted L1510
deleted L1926
deleted L2135
deleted L2136
deleted L2391
deleted L2392
deleted L2412
deleted L2413
deleted L2414
deleted L2434
deleted L2453
restored /// Stable diagnostic. at L267
restored /// Whether both images hold the same captured data allocation. at L917
kept: 115, deleted: 87, restored: 2
```

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---|---|---|---|
| 692–693 | Revalidating the whole declaration per request would make a capture quadratic in its pinned-request count. | This states the non-obvious performance reason for validating only the new pinned request. That complexity bound is no longer stated. | `CaptureSpec::discover_pinned` |

LOST: 1

## Verbatim restorations applied

restored at L620
restored: 1
