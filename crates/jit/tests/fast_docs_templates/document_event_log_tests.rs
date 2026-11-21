//! Event-log coverage for document reference mutations (@/inv/event-log)
//!
//! `jit doc add` and `jit doc remove` mutate an issue's `documents` field, so
//! each must append an `issue_updated` event with `fields: ["documents"]`,
//! mirroring `issue update` / `bulk_update` / dependency commands.
use jit::domain::identity::IssueId;
use jit::domain::EventBody;
use jit::storage::IssueStore;
use jit::test_harness::TestHarness;

/// Assert the last event is `issue_updated` for `issue_id` with the expected
/// actor and `fields` containing `documents`.
fn assert_last_event_is_documents_update(
    h: &TestHarness,
    issue_id: &IssueId,
    expected_actor: &str,
) {
    let events = h.storage.read_events().unwrap();
    let event = events.last().expect("event log should not be empty");

    assert_eq!(event.get_type(), "issue_updated");
    assert_eq!(
        event.issue_id().map(|id| id.as_str()),
        Some(issue_id.as_str())
    );

    match event.body() {
        EventBody::IssueUpdated {
            updated_by, fields, ..
        } => {
            assert_eq!(updated_by, expected_actor);
            assert!(
                fields.contains(&"documents".to_string()),
                "fields should contain 'documents', got {:?}",
                fields
            );
        }
        other => panic!("Expected IssueUpdated event, got {:?}", other),
    }
}

#[test]
fn test_add_document_reference_logs_issue_updated_event() {
    let h = TestHarness::new();
    let id = h.create_issue("Doc add event");

    h.executor
        .documents()
        .add_document_reference(&id, "docs/spec.md", None, None, None)
        .unwrap();

    assert_last_event_is_documents_update(&h, &id, "doc-add");
}

#[test]
fn test_remove_document_reference_logs_issue_updated_event() {
    let h = TestHarness::new();
    let id = h.create_issue("Doc remove event");

    h.executor
        .documents()
        .add_document_reference(&id, "docs/spec.md", None, None, None)
        .unwrap();

    h.executor
        .documents()
        .remove_document_reference(&id, "docs/spec.md")
        .unwrap();

    assert_last_event_is_documents_update(&h, &id, "doc-remove");
}

// ========== Idempotent re-add (jit:8917c558) ==========
//
// Identity is (issue, path): re-adding a path already linked to the issue
// updates that entry in place instead of appending a duplicate. The commit
// pin always reflects the invocation, as on a fresh add (supplied pins,
// omitted records unpinned, re-pointing a stale pin). `label` and `doc_type`
// follow the partial-update convention of `issue update` — an omitted flag
// (`None`) leaves the existing value alone rather than clearing it — while
// the scanned `format`/`assets` are always the freshly computed result,
// mirroring a fresh add.

#[test]
fn test_add_document_reference_same_path_updates_in_place() {
    let h = TestHarness::new();
    let id = h.create_issue("Doc re-add dedup");

    let (first, _) = h
        .executor
        .documents()
        .add_document_reference(&id, "docs/spec.md", None, None, None)
        .unwrap();
    assert!(
        !first.updated,
        "first add of a new path must not be flagged updated"
    );

    let (second, _) = h
        .executor
        .documents()
        .add_document_reference(&id, "docs/spec.md", None, None, None)
        .unwrap();
    assert!(
        second.updated,
        "re-add of an already-linked path must be flagged updated"
    );

    let listed = h
        .executor
        .documents()
        .list_document_references(&id)
        .unwrap();
    assert_eq!(
        listed.items.len(),
        1,
        "re-adding the same path must not duplicate the reference"
    );
    assert_eq!(listed.items[0].document.path, "docs/spec.md");
}

#[test]
fn test_add_document_reference_same_path_identical_is_noop() {
    let h = TestHarness::new();
    let id = h.create_issue("Doc re-add event tag");

    h.executor
        .documents()
        .add_document_reference(&id, "docs/spec.md", None, None, None)
        .unwrap();
    assert_last_event_is_documents_update(&h, &id, "doc-add");

    let issue_before = h.storage.load_issue(&id).unwrap();
    let events_before = h.storage.read_events().unwrap();
    h.executor
        .documents()
        .add_document_reference(&id, "docs/spec.md", None, None, None)
        .unwrap();
    let issue_after = h.storage.load_issue(&id).unwrap();
    assert_eq!(issue_after.updated_at, issue_before.updated_at);
    assert_eq!(issue_after.documents, issue_before.documents);
    assert_eq!(h.storage.read_events().unwrap(), events_before);
}

#[test]
fn test_add_document_reference_same_path_refreshes_given_metadata() {
    let h = TestHarness::new();
    let id = h.create_issue("Doc re-add metadata refresh");

    h.executor
        .documents()
        .add_document_reference(&id, "docs/spec.md", None, Some("Draft"), Some("design"))
        .unwrap();

    let (result, _) = h
        .executor
        .documents()
        .add_document_reference(
            &id,
            "docs/spec.md",
            Some("abc1234"),
            Some("Final"),
            Some("spec"),
        )
        .unwrap();

    assert_eq!(result.document.commit.as_deref(), Some("abc1234"));
    assert_eq!(result.document.label.as_deref(), Some("Final"));
    assert_eq!(result.document.doc_type.as_deref(), Some("spec"));
    assert_last_event_is_documents_update(&h, &id, "doc-update");

    let listed = h
        .executor
        .documents()
        .list_document_references(&id)
        .unwrap();
    assert_eq!(listed.items.len(), 1);
    assert_eq!(listed.items[0].document.label.as_deref(), Some("Final"));
}

#[test]
fn test_add_document_reference_same_path_refreshes_pin_preserves_metadata() {
    let h = TestHarness::new();
    let id = h.create_issue("Doc re-add metadata preserved");

    h.executor
        .documents()
        .add_document_reference(
            &id,
            "docs/spec.md",
            Some("abc1234"),
            Some("Draft"),
            Some("design"),
        )
        .unwrap();

    // Re-add with no metadata flags: descriptive metadata (label/doc_type)
    // survives, while the commit pin behaves exactly as on a fresh add — an
    // omitted --commit records the reference unpinned, re-pointing a stale pin
    // at the current version instead of preserving it (the steward re-run
    // workflow: refresh the link after the document changed).
    let (result, _) = h
        .executor
        .documents()
        .add_document_reference(&id, "docs/spec.md", None, None, None)
        .unwrap();

    assert_eq!(
        result.document.commit, None,
        "an omitted --commit on re-add must shed the stale pin, not preserve it"
    );
    assert_eq!(result.document.label.as_deref(), Some("Draft"));
    assert_eq!(result.document.doc_type.as_deref(), Some("design"));
}

#[test]
fn test_add_document_reference_new_path_appends() {
    let h = TestHarness::new();
    let id = h.create_issue("Doc add distinct paths");

    h.executor
        .documents()
        .add_document_reference(&id, "docs/spec.md", None, None, None)
        .unwrap();
    h.executor
        .documents()
        .add_document_reference(&id, "docs/other.md", None, None, None)
        .unwrap();

    let listed = h
        .executor
        .documents()
        .list_document_references(&id)
        .unwrap();
    assert_eq!(listed.items.len(), 2, "distinct paths must both be kept");

    let paths: Vec<&str> = listed
        .items
        .iter()
        .map(|d| d.document.path.as_str())
        .collect();
    assert!(paths.contains(&"docs/spec.md"));
    assert!(paths.contains(&"docs/other.md"));

    // Both are genuine adds, not updates.
    let events = h.storage.read_events().unwrap();
    let add_tags: Vec<_> = events
        .iter()
        .filter_map(|e| match e.body() {
            EventBody::IssueUpdated { updated_by, .. } => Some(updated_by.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(add_tags, vec!["doc-add", "doc-add"]);
}
