//! Tests for atomic variadic `jit dep add` (jit:c8518f2a).
//!
//! `add_dependencies` validates every requested edge against the would-be-final
//! graph before writing anything. A batch with any rejected edge leaves the
//! dependency set and the event log unchanged, and the error names every
//! rejected edge in request order.
use jit::errors::DependencyBatchRejectedError;
use jit::storage::IssueStore;
use jit::test_harness::TestHarness;
use jit::test_utils::add_reducing_edge;
use jit::test_utils::issue_id;

/// A cycle among the targets rejects the whole batch: neither a valid sibling
/// nor a sibling that would reduce an existing edge is written, the shadowed
/// edge stays, and no event is logged.
#[test]
fn test_add_dependencies_cycle_rejects_valid_and_reducing_siblings_atomically() {
    let h = TestHarness::new();
    let [x, y, z, w, cycle] = ["X", "Y", "Z", "W", "Cycle"].map(|name| h.create_issue(name));
    add_reducing_edge(&h.executor, &x, &y).unwrap();
    add_reducing_edge(&h.executor, &x, &z).unwrap();
    add_reducing_edge(&h.executor, &cycle, &x).unwrap();
    let events_before = h.storage.read_events().unwrap().len();

    // Y -> Z would remove X -> Z, Y -> W is valid, and Y -> Cycle closes
    // Y <- X <- Cycle.
    let error = h
        .executor
        .graph()
        .add_dependencies(&y, &[z.clone(), w, cycle.clone()])
        .expect_err("the cycle must reject the batch");

    let named = error
        .downcast_ref::<DependencyBatchRejectedError>()
        .expect("must be a typed DependencyBatchRejectedError")
        .rejected()
        .iter()
        .map(|(target, _)| target.clone())
        .collect::<Vec<_>>();
    assert_eq!(named, [cycle.to_string()]);
    assert!(h.get_issue(&y).dependencies.is_empty());
    assert!([y, z]
        .iter()
        .all(|id| h.get_issue(&x).dependencies.contains(id)));
    assert_eq!(h.storage.read_events().unwrap().len(), events_before);
}

/// Rejections are rendered in request order, not grouped by the validation
/// phase that discovered them. Here the first target fails graph validation
/// after the later target has already failed to resolve.
#[test]
fn test_mixed_batch_rejections_preserve_request_order() {
    let h = TestHarness::new();
    let a = h.create_issue("A");
    let cycle_target = h.create_issue("Cycle target");

    add_reducing_edge(&h.executor, &cycle_target, &a).unwrap();
    let absent = issue_id(1);

    let error = h
        .executor
        .graph()
        .add_dependencies(&a, &[cycle_target.clone(), absent.clone()])
        .expect_err("both the earlier cycle and later unresolved id must reject the batch");
    let rejected = error
        .downcast_ref::<DependencyBatchRejectedError>()
        .expect("must be a typed batch rejection")
        .rejected()
        .iter()
        .map(|(target, _)| target.as_str())
        .collect::<Vec<_>>();

    assert_eq!(rejected, vec![cycle_target.as_str(), absent.as_str()]);
}

#[test]
fn test_add_dependencies_leaves_unrelated_redundancy_for_validate() {
    let h = TestHarness::new();
    let [a, b, c, source, target] =
        ["A", "B", "C", "Source", "Target"].map(|name| h.create_issue(name));
    add_reducing_edge(&h.executor, &a, &b).unwrap();
    add_reducing_edge(&h.executor, &b, &c).unwrap();
    let mut unreduced = h.get_issue(&a);
    unreduced.dependencies.push(c.clone());
    jit::test_harness::seed_memory_issue(&h.storage, &unreduced);

    let result = add_reducing_edge(&h.executor, &source, &target).unwrap();
    assert_eq!(result.added, [target]);
    assert!(result.reduced.is_empty());

    assert_eq!(h.get_issue(&a).dependencies, unreduced.dependencies);
    let violation = h
        .executor
        .validation()
        .validate_silent()
        .unwrap_err()
        .to_string();
    assert!(
        violation.contains(&format!(
            "Issue {} has redundant dependency on {}",
            a.short_id(),
            c.short_id()
        )),
        "{violation}"
    );
}

/// REQ-01/02/03 all-valid batch: every edge applies, exactly one
/// `issue_updated` event covers the whole batch (not one per edge).
#[test]
fn test_add_dependencies_all_valid_batch_applies_everything_with_one_event() {
    let h = TestHarness::new();
    let a = h.create_issue("A");
    let b = h.create_issue("B");
    let c = h.create_issue("C");

    let events_before = h.storage.read_events().unwrap().len();

    let result = h
        .executor
        .graph()
        .add_dependencies(&a, &[b.clone(), c.clone()])
        .unwrap();
    assert_eq!(result.added.len(), 2);

    let loaded_a = h.storage.load_issue(&a).unwrap();
    assert!(loaded_a.dependencies.contains(&b));
    assert!(loaded_a.dependencies.contains(&c));

    // A fresh, dependency-free issue is `ready`; gaining two unmet
    // dependencies in the same batch demotes it to `backlog` (one
    // `IssueStateChanged` event) alongside the single `IssueUpdated`
    // (`dependency-add`) event covering BOTH new edges — not one
    // `IssueUpdated` per edge, since the whole batch applied in one pass.
    let events_after = h.storage.read_events().unwrap();
    let new_events = &events_after[events_before..];
    assert_eq!(
        new_events.len(),
        2,
        "expected exactly the demotion event plus one batch dependency-add event, got {new_events:?}"
    );
    let updated = new_events
        .iter()
        .filter(|e| e.get_type() == "issue_updated")
        .count();
    assert_eq!(
        updated, 1,
        "one atomic batch add covering two edges should log exactly one issue_updated event, got {new_events:?}"
    );
    assert!(new_events
        .iter()
        .all(|e| e.issue_id().map(|id| id.as_str()) == Some(a.as_str())));
}

/// A batch mixing a valid edge with an implied one succeeds as a whole: the
/// valid edge is added and the implied one is skipped.
#[test]
fn test_add_dependencies_batch_adds_valid_edge_and_skips_implied_sibling() {
    let h = TestHarness::new();
    let a = h.create_issue("A");
    let b = h.create_issue("B");
    let c = h.create_issue("C");
    let d = h.create_issue("D");

    add_reducing_edge(&h.executor, &a, &b).unwrap();
    add_reducing_edge(&h.executor, &b, &c).unwrap();

    // D is a fresh, non-redundant edge; C is self-redundant (A already
    // reaches C via A -> B -> C).
    let result = h
        .executor
        .graph()
        .add_dependencies(&a, &[d.clone(), c.clone()])
        .expect("an implied sibling must not reject the batch");

    assert_eq!(result.added, vec![d.clone()]);
    assert_eq!(result.implied.len(), 1);
    assert_eq!(result.implied[0].edge.to, c);

    let loaded_a = h.storage.load_issue(&a).unwrap();
    assert!(loaded_a.dependencies.contains(&d));
    assert!(loaded_a.dependencies.contains(&b));
    assert!(!loaded_a.dependencies.contains(&c));

    assert!(h.executor.validation().validate_silent().is_ok());
}

/// An add that shadows an edge on another issue drops that edge and logs a
/// `dependency_reduced` event on that other issue.
#[test]
fn test_add_dependencies_logs_dependency_reduced_on_the_other_issue() {
    let h = TestHarness::new();
    let x = h.create_issue("X");
    let y = h.create_issue("Y");
    let z = h.create_issue("Z");

    add_reducing_edge(&h.executor, &x, &y).unwrap();
    add_reducing_edge(&h.executor, &x, &z).unwrap();

    // Y -> Z makes the pre-existing X -> Z redundant (X reaches Z via X->Y->Z).
    let result = add_reducing_edge(&h.executor, &y, &z)
        .expect("the add must succeed and drop the shadowed edge");
    assert_eq!(result.added, vec![z.clone()]);

    let loaded_x = h.storage.load_issue(&x).unwrap();
    assert!(!loaded_x.dependencies.contains(&z));
    assert!(loaded_x.dependencies.contains(&y));

    let events = h.storage.read_events().unwrap();
    assert!(
        events.iter().any(|e| e.get_type() == "dependency_reduced"
            && e.issue_id().map(|id| id.as_str()) == Some(x.as_str())),
        "expected a dependency_reduced event on X"
    );

    assert!(h.executor.validation().validate_silent().is_ok());
}
