//! Wiring for repository reduction checks, repairs and dependency addition.
use jit::commands::DependencyEdge;
use jit::domain::identity::IssueId;
use jit::storage::IssueStore;
use jit::test_harness::{seed_memory_issue, TestHarness};
use jit::test_utils::add_reducing_edge;

fn redundant_triangle() -> (TestHarness, IssueId, IssueId, IssueId) {
    let h = TestHarness::new();
    let a = h.create_issue("A");
    let b = h.create_issue("B");
    let c = h.create_issue("C");
    add_reducing_edge(&h.executor, &b, &c).unwrap();
    add_reducing_edge(&h.executor, &a, &b).unwrap();
    let mut issue = h.get_issue(&a);
    issue.dependencies.push(c.clone());
    seed_memory_issue(&h.storage, &issue);
    (h, a, b, c)
}

#[test]
fn test_validate_explains_the_redundant_edge_with_its_alternative_path() {
    let (h, a, b, c) = redundant_triangle();
    let error = h
        .executor
        .validation()
        .validate_silent()
        .unwrap_err()
        .to_string();
    let path = format!("{} → {} → {}", a.short_id(), b.short_id(), c.short_id());
    assert!(error.contains(&path), "{error}");
}

#[test]
fn test_validate_with_fix_removes_and_logs_the_redundant_edge() {
    let (h, a, b, c) = redundant_triangle();
    let events_before = h.storage.read_events().unwrap().len();
    let (count, _, _, _) = h.executor.validation().validate_with_fix(false).unwrap();

    assert_eq!(count, 1);
    assert_eq!(h.get_issue(&a).dependencies, [b]);
    let events = h.storage.read_events().unwrap();
    let [event] = &events[events_before..] else {
        panic!("expected one repair event");
    };
    assert!(matches!(event.body(),
        jit::domain::EventBody::DependencyReduced { issue_id, old_count: 2, new_count: 1, removed_deps, .. }
        if *issue_id == a && removed_deps == &[c]
    ));
}

#[test]
fn test_validate_with_fix_reports_the_cycle_and_skips_reduction() {
    let (h, a, _, c) = redundant_triangle();
    let mut sink = h.get_issue(&c);
    sink.dependencies.push(c.clone());
    seed_memory_issue(&h.storage, &sink);
    let before = h.get_issue(&a).dependencies;

    let (_, messages, report, _) = h.executor.validation().validate_with_fix(false).unwrap();

    let cycle = format!("Dependency cycle: {c} → {c}");
    assert!(
        messages.iter().any(|message| message.contains(&cycle)),
        "{messages:?}"
    );
    let (failure, _) = report.into_parts();
    assert!(format!("{:#}", failure.unwrap()).contains(&cycle));
    assert_eq!(h.get_issue(&a).dependencies, before);
}

// ============================================================================
// Dependency addition keeps the graph transitively reduced
// ============================================================================

/// An edge that bypasses existing edges is added, and those edges are removed
/// in the same publication and reported as source and target pairs.
#[test]
fn test_add_dependencies_removes_and_reports_the_edges_it_makes_redundant() {
    let h = TestHarness::new();
    let a = h.create_issue("A");
    let b = h.create_issue("B");
    let c = h.create_issue("C");
    add_reducing_edge(&h.executor, &a, &c).unwrap();
    add_reducing_edge(&h.executor, &a, &b).unwrap();

    let result = add_reducing_edge(&h.executor, &b, &c).unwrap();

    assert_eq!(result.added, std::slice::from_ref(&c));
    assert_eq!(
        result.reduced,
        [DependencyEdge {
            from: a.clone(),
            to: c.clone()
        }]
    );
    assert_eq!(h.get_issue(&a).dependencies, std::slice::from_ref(&b));
    assert_eq!(h.get_issue(&b).dependencies, [c]);
    assert!(h.executor.validation().validate_silent().is_ok());
}

/// A requested edge the graph already implies writes nothing and is reported
/// with the dependency path that implies it.
#[test]
fn test_add_dependencies_skips_an_implied_edge_and_reports_its_path() {
    let h = TestHarness::new();
    let a = h.create_issue("A");
    let b = h.create_issue("B");
    let c = h.create_issue("C");
    add_reducing_edge(&h.executor, &b, &c).unwrap();
    add_reducing_edge(&h.executor, &a, &b).unwrap();
    let events_before = h.storage.read_events().unwrap().len();

    let result = add_reducing_edge(&h.executor, &a, &c).unwrap();

    assert!(result.added.is_empty() && result.reduced.is_empty());
    let [implied] = result.implied.as_slice() else {
        panic!("expected one implied edge: {:?}", result.implied);
    };
    assert_eq!((&implied.edge.from, &implied.edge.to), (&a, &c));
    assert_eq!(implied.path, [a.clone(), b.clone(), c]);
    assert_eq!(h.get_issue(&a).dependencies, [b]);
    assert_eq!(h.storage.read_events().unwrap().len(), events_before);
}

/// An implied request leaves redundancy it did not cause in place: given
/// `X → A → B → C` beside a pre-existing shortcut `X → C`, adding `A → C`
/// succeeds and writes no record or event.
#[test]
fn test_add_dependencies_implied_request_leaves_preexisting_redundancy_unchanged() {
    let h = TestHarness::new();
    let [x, a, b, c] = ["X", "A", "B", "C"].map(|title| h.create_issue(title));
    for (from, to) in [(&x, &a), (&a, &b), (&b, &c)] {
        add_reducing_edge(&h.executor, from, to).unwrap();
    }
    let mut shortcut = h.get_issue(&x);
    shortcut.dependencies.push(c.clone());
    seed_memory_issue(&h.storage, &shortcut);
    let snapshot =
        || serde_json::to_vec(&(h.all_issues(), h.storage.read_events().unwrap())).unwrap();
    let before = snapshot();

    let result = add_reducing_edge(&h.executor, &a, &c).unwrap();

    assert_eq!(result.implied.len(), 1);
    assert!(result.added.is_empty() && result.reduced.is_empty());
    assert_eq!(snapshot(), before);
}
