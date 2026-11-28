# crates/jit/src/storage/reference.rs — round 6 listing (42e49d64)

Line numbers in the audit tables refer to the file as the auditor left it, before the restorations, the fragment rewrap and rustfmt; old line numbers refer to the start commit.

## Exhaustive audit (Part A: every comment; Part B: every deletion since the start commit, check e)

## Part A

Audited reference.rs (`/home/vkaskivuo/Projects/just-in-time/.agents/worktrees/agent-c7-42e49d64-storage-reference/crates/jit/src/storage/reference.rs`). `git diff --check` passed, and every non-comment byte matched both `HEAD` and `c99fc88ee`. All original evidence citations are present. The file has no protected clap or JsonSchema rustdoc and no doctests.

The line column shows the pre-audit line, followed by its final line if it moved. An arrow alone marks a restoration. Source paths are relative to `crates/jit/src`, except `scripts/` paths, which are repository-relative.

| line | text (first 80 chars) | decision | category or delete reason | home |
|---|---|---|---|---|
| 1 | //! Storage facts an adopter has to know are defined in code, not in prose: | keep | orientation | — |
| 2 | //! identifier shapes, the event log, and issue, gate-run and verdict records. [ | keep | orientation | — |
| 3 | //! that page, so it is generated from the definitions the binary writes with | keep | orientation | — |
| 4 | //! (`@/inv/single-source-prose`). | keep | evidence | — |
| 25 | /// The command that renders [`REFERENCE_PATH`] from these definitions, name | delete | Duplicate | scripts/generate-storage-records-reference.sh:17 |
| 26 | /// the conformance test's message so a stale reference carries its own repa | delete | Duplicate | scripts/generate-storage-records-reference.sh:17 |
| 30 → 28 | /// The page states that a short id is always long enough to hand back as an id | keep | invariant | — |
| 31 → 29 | /// prefix. That holds only while the short id is at least as wide as the | keep | invariant | — |
| 32 → 30 | /// resolvable minimum, so the claim is checked at compile time against the two | keep | invariant | — |
| 33 → 31 | /// constants it is drawn from. | keep | invariant | — |
| 36 → 34 | /// The fields of a recorded gate run: one variant per [`GateRunResult`] field. | keep | invariant | — |
| 37 | /// | delete | Empty paragraph separator | restates |
| 38 | /// [`GateRunField::as_str`] is the JSON key serde writes for the field. | delete | Duplicate | storage/reference.rs:101 |
| 39 | /// Conformance tests hold this list against the schema schemars derives from | delete | Duplicate | domain/types.rs:826 |
| 40 | /// [`GateRunResult`], so the record and the projection cannot diverge. | delete | Duplicate | domain/types.rs:826 |
| 67 | /// `tokens` as code spans joined into an English alternative: `a` or `b`, or | delete | Restates the match arms | restates |
| 68 | /// `a`, `b`, or `c`. | delete | Restates the match arms | restates |
| 83 → 75 | /// Every field of the record, in [`GateRunResult`] declaration order. | keep | contract | — |
| 109 → 101 | /// The JSON key serde writes for this field. | keep | contract | — |
| 276 | /// How a field appears in the stored JSON when it carries no value. | delete | Restates the variants | restates |
| 277 | /// | delete | Empty paragraph separator | restates |
| 278 | /// Read off the sample records this module serializes rather than declared, so | delete | Duplicate | storage/reference.rs:391 |
| 279 | /// tracks the record's serde attributes instead of mirroring them. | delete | Duplicate | storage/reference.rs:391 |
| 352 → 340 | /// Fixed timestamp for the reference's sample records, so the projection is | keep | rationale | — |
| 353 → 341 | /// deterministic. | keep | rationale | — |
| 358 → 346 | /// A gate run with every optional field set: the widest record the encoding can | keep | rationale | — |
| 359 → 347 | /// write, here an exec checker that jit ended at its timeout and that reported | keep | rationale | — |
| 360 → 348 | /// its interruption from a `SIGTERM` handler. | keep | rationale | — |
| 361 → 349 | /// | keep | rationale | — |
| 362 | /// The struct literal is exhaustive, so a field added to [`GateRunResult`] fail | delete | Restates struct literal exhaustiveness | restates |
| 363 → 350 | /// The status and findings are derived the | keep | rationale | — |
| 364 → 351 | /// way execution derives them, so the sample is a record jit could write. | keep | rationale | — |
| 369 → 356 | // 128 + SIGTERM: the checker's handler exits the way the default action rep | keep | rationale | — |
| 398 | // Produced by the same builder the evaluator digests with, so the | delete | Shared builder documented at its definition | domain/repository_inputs.rs:17 |
| 399 | // sample cannot show a value the encoding could not have written. | delete | Repeats the sample's rationale and overstates the encoding guarantee | storage/reference.rs:350 |
| → 391 | /// Encoding this next to [`sample_gate_run`] is what tells the projection wheth | keep | rationale | — |
| → 392 | /// an unset field is written as `null` or left out, so no hand-kept nullability | keep | rationale | — |
| → 393 | /// list exists to drift from the record's serde attributes. | keep | rationale | — |
| → 428 | /// Fails unless the fields a gate-run record needs to load, read off the schema | keep | contract | — |
| → 429 | /// derived from its serde attributes, are exactly its `always` fields; the page | keep | contract | — |
| → 430 | /// states that equality. | keep | contract | — |
| 460 | /// Each line is [`serialize_event`] of an [`Event`](crate::domain::Event) plus | delete | Repeats the serializer contract | repository_state/mutation.rs:600 |
| 461 | /// the terminating newline the finalizer appends — so the block is an encoding | delete | Repeats the newline contract | repository_state/mutation.rs:621 |
| 462 → 451 | /// The three tags span the | keep | rationale | — |
| 463 → 452 | /// scopes an adopter has to tell apart: two issue-scoped records that name thei | keep | rationale | — |
| 464 → 453 | /// issue, and a repository-scoped record that carries no `issue_id`. | keep | rationale | — |
| 481 → 470 | /// Escape the markdown table cell separator so a `\|` in a description cannot | keep | rationale | — |
| 482 → 471 | /// break the rendered row. | keep | rationale | — |
| 487 → 476 | /// # Errors | keep | contract | — |
| 488 → 477 | /// | keep | contract | — |
| 489 → 478 | /// Propagates a `serde_json` failure while encoding one of the sample records. | keep | contract | — |
| 499 → 488 | // One line per rule, so the interpolated minimum cannot skew the wrapping. | keep | rationale | — |
| 641 → 630 | /// Absolute path of the committed reference, resolved from the crate root s | keep | rationale | — |
| 642 → 631 | /// the test is independent of the process working directory. | keep | rationale | — |
| 672 | /// REQ-04 (encoding): the projected keys are the keys the record actually | delete | Restates the test name and assertion | restates |
| 673 | /// writes — the same `serde_json` encoding the repository-state finalizer | delete | Repeats the serializer contract | repository_state/mutation.rs:579 |
| 674 | /// persists. | delete | Repeats the serializer contract | repository_state/mutation.rs:579 |
| → 788 | /// REQ-02: the page states the event-log serialization and links the tag | keep | evidence | — |
| → 789 | /// catalog instead of copying it — no tag beyond the three sampled records | keep | evidence | — |
| → 790 | /// appears on the page (`@/inv/single-source-prose`). | keep | evidence | — |

## Part B

This table includes removals observed before and after the audit. `restore` marks lines reinstated verbatim. The named finding at old L565 is covered by the whole-file equality assertion at `storage/reference.rs:823`.

| old line | text (first 80 chars) | verdict |
|---|---|---|
| 1 | //! Projection of the on-disk record layout into a committed markdown reference. | home scripts/generate-storage-records-reference.sh:4 |
| 2 | //! | restates |
| 7 | //! | restates |
| 8 | //! Every claim on the page is derived rather than restated: | home storage/reference.rs:3 |
| 9 | //! | restates |
| 10 | //! - The identifier widths come from the constants that enforce them: | home storage/reference.rs:553 |
| 11 | //!   [`SHORT_ID_LENGTH`], the width [`Issue::short_id`](crate::domain::Issue::s | home domain/types.rs:527 |
| 12 | //!   truncates to, and [`IssueIdPrefix::MIN_ID_PREFIX_LENGTH`], the minimum | home domain/identity.rs:336 |
| 13 | //!   [`IssueIdPrefix`] accepts. | home domain/identity.rs:336 |
| 14 | //! - The event-log sample lines are [`EventTag::sample`] records encoded by | home storage/reference.rs:464 |
| 15 | //!   [`serialize_event`] with the newline terminator the finalizer's positioned | home repository_state/mutation.rs:600 |
| 16 | //!   append adds to each line (`compose_events`). The tag vocabulary is NOT res | home repository_state/mutation.rs:621 and storage/reference.rs:572 |
| 17 | //!   catalog's own projection ([`crate::domain::event_catalog::event_catalog`]) | home storage/reference.rs:572 |
| 18 | //!   links to. | home storage/reference.rs:572 |
| 19 | //! - The gate-run path comes from | home repository_state/path.rs:119 |
| 20 | //!   [`VirtualPath::gate_run_record`](crate::repository_state::VirtualPath::gat | home repository_state/path.rs:119 |
| 21 | //!   shared by the repository-state finalizer and storage readers; the record's | home repository_state/mutation.rs:975 and storage/gate_run_reader.rs:92 |
| 22 | //!   example is a [`GateRunResult`] encoded by [`serialize_gate_run`]; each fie | home storage/reference.rs:480 |
| 23 | //!   read off that encoding, and rendering fails unless the schema derived from | home storage/reference.rs:391 and storage/reference.rs:428 |
| 24 | //!   the record requires exactly its `always` fields on load. | home storage/reference.rs:428 |
| 25 | //! - Verdict paths come from their `VirtualPath` | home repository_state/path.rs:137 |
| 26 | //!   constructors, and their examples use the same serializers as their | home repository_state/mutation.rs:584 and storage/reference.rs:481 |
| 27 | //!   finalizers. Their field rows are checked against schemas derived from thei | home storage/reference.rs:719 and storage/reference.rs:737 |
| 28 | //!   record types and their serialized keys. | home storage/reference.rs:719 and storage/reference.rs:737 |
| 29 | //! - [`GateRunField`] names the record's fields. Conformance tests hold it agai | home storage/reference.rs:34 |
| 30 | //!   the property list schemars derives from [`GateRunResult`] itself and again | home storage/reference.rs:655 and storage/reference.rs:676 |
| 31 | //!   the serialized record, so a field added to the record fails the suite unti | home domain/types.rs:826 and storage/reference.rs:676 |
| 32 | //!   the page documents it, and a golden test asserts the committed page equals | home storage/reference.rs:823 |
| 33 | //!   the projection. | home storage/reference.rs:825 |
| 52 | /// Repo-relative path of the committed reference this module projects. | restates |
| 55 | /// The command that renders [`REFERENCE_PATH`] from these definitions, name | home scripts/generate-storage-records-reference.sh:17 |
| 56 | /// the conformance test's message so a stale reference carries its own repa | home scripts/generate-storage-records-reference.sh:17 |
| 67 | /// | restates |
| 68 | /// [`GateRunField::as_str`] is the JSON key serde writes for the field. | home storage/reference.rs:101 |
| 69 | /// Conformance tests hold this list against the schema schemars derives from | home domain/types.rs:826 |
| 70 | /// [`GateRunResult`], so the record and the projection cannot diverge. | home domain/types.rs:826 |
| 73 | /// `schema_version` | restates |
| 75 | /// `run_id` | restates |
| 77 | /// `gate_key` | restates |
| 79 | /// `stage` | restates |
| 81 | /// `issue_id` | restates |
| 83 | /// `commit` | restates |
| 85 | /// `branch` | restates |
| 87 | /// `status` | restates |
| 89 | /// `started_at` | restates |
| 91 | /// `completed_at` | restates |
| 93 | /// `duration_ms` | restates |
| 95 | /// `exit_code` | restates |
| 97 | /// `termination` | restates |
| 99 | /// `stdout` | restates |
| 101 | /// `stderr` | restates |
| 103 | /// `command` | restates |
| 105 | /// `by` | restates |
| 107 | /// `message` | restates |
| 109 | /// `findings` | restates |
| 111 | /// `inputs_digest` | restates |
| 113 | /// `origin` | restates |
| 115 | /// `evaluation_stability` | restates |
| 119 | /// `tokens` as code spans joined into an English alternative: `a` or `b`, or | restates |
| 120 | /// `a`, `b`, or `c`. | restates |
| 189 | /// What the field records. | restates |
| 329 | /// How a field appears in the stored JSON when it carries no value. | restates |
| 330 | /// | restates |
| 331 | /// Read off the sample records this module serializes rather than declared, so | home storage/reference.rs:391 |
| 332 | /// tracks the record's serde attributes instead of mirroring them. | home storage/reference.rs:391 |
| 335 | /// The field always carries a value. | restates |
| 337 | /// The key is written with a `null` value when the field is unset. | restates |
| 339 | /// The key is left out of the object entirely when the field is unset. | restates |
| 344 | /// The presence as the reference's table renders it. | restates |
| 354 | /// Run id used in the reference's example record, chosen so the example's path | restates |
| 355 | /// and its `run_id` field are visibly the same string. | restates |
| 362 | /// Issue id used in the reference's example record, which its path names too. | restates |
| 383 | /// The run record's path as the reference prints it, with the ids as placeholde | restates |
| 423 | /// The struct literal is exhaustive, so a field added to [`GateRunResult`] fail | restates |
| 424 | /// to compile until it is sampled here. The status and findings are derived the | restates for the removed sentence fragment |
| 459 | // Produced by the same builder the evaluator digests with, so the | home domain/repository_inputs.rs:17 |
| 460 | // sample cannot show a value the encoding could not have written. | home storage/reference.rs:350 |
| 467 | /// The same run with every optional field cleared. | restates |
| 468 | /// | restates |
| 469 | /// Encoding this next to [`sample_gate_run`] is what tells the projection wheth | restore |
| 470 | /// an unset field is written as `null` or left out, so no hand-kept nullability | restore |
| 471 | /// list exists to drift from the record's serde attributes. | restore |
| 490 | /// Every field paired with its presence, read off the encoding of | restates |
| 491 | /// [`sample_gate_run_minimal`]. | restates |
| 492 | /// | restates |
| 493 | /// A key the encoder leaves out of the cleared record is omitted when unset; a | restates |
| 494 | /// key it writes as `null` is nullable; anything else always carries a value. | restates |
| 511 | /// Fails unless the fields a gate-run record needs to load, read off the schema | restore |
| 512 | /// derived from its serde attributes, are exactly its `always` fields; the page | restore |
| 513 | /// states that equality. | restore |
| 534 | /// The event-log sample block: one encoded record per listed tag. | restates |
| 535 | /// | restates |
| 536 | /// Each line is [`serialize_event`] of an [`Event`](crate::domain::Event) plus | home repository_state/mutation.rs:600 |
| 537 | /// the terminating newline the finalizer appends — so the block is an encoding | home repository_state/mutation.rs:621 |
| 538 | /// of real records rather than a transcription of one. The three tags span the | home repository_state/mutation.rs:621 for the removed sentence fragment |
| 563 | /// Render the storage-record reference. | restates |
| 564 | /// | restates |
| 565 | /// The returned string is the page's full contents. The identifier widths come | home storage/reference.rs:823 and storage/reference.rs:553 |
| 566 | /// from the constants that enforce them, the event-log block from | home storage/reference.rs:553 and storage/reference.rs:464 |
| 567 | /// [`EventTag::sample`] records encoded the way the log is written, and the | home storage/reference.rs:464 |
| 568 | /// gate-run, and verdict paths, example records, and field | home storage/reference.rs:484 and storage/reference.rs:480 |
| 569 | /// tables from their path constructors and record types — so the page cannot | home storage/reference.rs:3 |
| 570 | /// drift from the code that writes and reads the files. The conformance test in | home storage/reference.rs:823 |
| 571 | /// this module asserts the committed file equals this output. | home storage/reference.rs:823 |
| 572 | /// | restates |
| 581 | // The run's path, straight from the constructor finalization and readers | home repository_state/path.rs:119 |
| 582 | // share, so the page names the live layout rather than a prose copy of it. | home repository_state/path.rs:119 |
| 737 | /// REQ-04 (field completeness): the projected field list must be exactly th | home domain/types.rs:826 |
| 738 | /// property list schemars derives from `GateRunResult`. | home domain/types.rs:826 |
| 739 | /// | restates |
| 740 | /// This is what binds the page to the record type rather than to a mirror o | home domain/types.rs:826 |
| 741 | /// it: a field added to `GateRunResult` appears in the derived schema, and | home domain/types.rs:826 |
| 742 | /// suite fails here until `GateRunField` — and with it the page's table — | home domain/types.rs:826 |
| 743 | /// documents it. | home domain/types.rs:826 |
| 767 | /// REQ-04 (encoding): the projected keys are the keys the record actually | restates |
| 768 | /// writes — the same `serde_json` encoding the repository-state finalizer | home repository_state/mutation.rs:579 |
| 769 | /// persists. | home repository_state/mutation.rs:579 |
| 788 | /// Every field carries a description, and the table renders one row per fie | restates |
| 850 | /// The presence column reports what the encoding does, not what the table | restates |
| 851 | /// claims: `commit` keeps a `null` key when unset, `findings` drops out, an | restates |
| 852 | /// mandatory field is always written. | restates |
| 873 | /// REQ-01: a mutation derives each new issue's id as a UUID v4, and the sho | restates |
| 874 | /// id is the first `SHORT_ID_LENGTH` characters of an id — derived on read, | restates |
| 875 | /// never a stored field. | restates |
| 888 | // The record stores no short id: the encoded issue carries the full `id | restates |
| 889 | // and no key holding its truncation. | restates |
| 900 | /// REQ-03: the page names the path shared by finalization and readers, take | home repository_state/path.rs:119 |
| 901 | /// from the canonical path constructor rather than reconstructed. | home repository_state/path.rs:119 |
| 908 | /// REQ-02: the page states the event-log serialization and links the tag | restore |
| 909 | /// catalog instead of copying it — no tag beyond the three sampled records | restore |
| 910 | /// appears on the page (`@/inv/single-source-prose`). | restore |
| 939 | /// REQ-04 (projection freshness): the committed reference must equal the | restates |
| 940 | /// projection. Changing an identifier width, the record's fields, or its | restates |
| 941 | /// encoding without refreshing the page fails here. | restates |

## Edits:

Deletion lines use pre-audit numbering. Restoration lines use final numbering.

- deleted L25
- deleted L26
- deleted L37
- deleted L38
- deleted L39
- deleted L40
- deleted L67
- deleted L68
- deleted L276
- deleted L277
- deleted L278
- deleted L279
- deleted L362
- deleted L363 (first sentence fragment)
- deleted L398
- deleted L399
- restored “/// Encoding this next to [`sample_gate_run`] is what tells the projection whether” at L391
- restored “/// an unset field is written as `null` or left out, so no hand-kept nullability” at L392
- restored “/// list exists to drift from the record's serde attributes.” at L393
- restored “/// Fails unless the fields a gate-run record needs to load, read off the schema” at L428
- restored “/// derived from its serde attributes, are exactly its `always` fields; the page” at L429
- restored “/// states that equality.” at L430
- deleted L460
- deleted L461
- deleted L462 (first sentence fragment)
- deleted L672
- deleted L673
- deleted L674
- restored “/// REQ-02: the page states the event-log serialization and links the tag” at L788
- restored “/// catalog instead of copying it — no tag beyond the three sampled records” at L789
- restored “/// appears on the page (`@/inv/single-source-prose`).” at L790

kept: 31, deleted: 20, restored: 9

The kept count includes the two lines with sentence deletions. The final file has 40 comment lines.

## Contract-loss screen (adversarial check e, read-only)

| old line | removed text, verbatim and complete (the whole sentence) | why it is a contract | owning item (name it) |
|---:|---|---|---|
| 459 | Produced by the same builder the evaluator digests with, so the sample cannot show a value the encoding could not have written. | It states that the example’s digest follows the evaluator’s digest-building path, keeping the projected sample representative of a record the evaluator can write. | `sample_gate_run` (`inputs_digest`) |

LOST: 1

## Verbatim restorations applied

restored at L385
restored: 1
