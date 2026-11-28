//! Issue query operations
//!
//! This module provides CLI orchestration wrappers around domain query functions.
//! The wrappers handle storage access and delegate to pure domain functions.

use super::*;
use crate::domain::list_envelope::{collection_keys, ListEnvelope};
use crate::domain::queries::{query_all, query_listing, AllFilter};
use schemars::JsonSchema;
use serde::Serialize;

collection_keys! {
    /// Collection key of [`StateRollup`].
    ByStateKey = "by_state" as "StateRollup";
}

/// One `(state, count)` bucket in a [`StateRollup`].
///
/// Every [`State`] variant is represented, so `count` is `0` for a state with
/// no issues rather than the entry being omitted (see [`StateRollup`]).
#[derive(Debug, Serialize, JsonSchema)]
pub struct StateCount {
    /// The lifecycle state this bucket counts.
    pub state: State,
    /// Number of issues in that state (`0` when the state is unpopulated).
    pub count: usize,
}

/// Counts-by-state aggregation with a terminal-state rollup over a set of
/// issues selected by `jit query count --by state`.
///
/// `by_state` has one [`StateCount`] per [`State`] variant in [`State::ALL`]
/// order, zero-count states included, so the shape is stable and complete
/// (@/inv/domain-agnostic — the state list is enumerated, never hardcoded).
/// `count` is `by_state.len()` (one entry per state).
///
/// Effective-terminal semantics ([`Issue::effective_terminal_state`],
/// `Done`/`Rejected`): the two terminal tallies are reported separately because
/// a rejected issue is terminal but not delivered. `Archived` is
/// terminality-preserving, so an issue archived from `Done` counts toward `done`
/// and one archived from `Rejected` toward `rejected`; an `Archived` issue with a
/// non-terminal origin is not effectively terminal and counts as `open`. `open` is every issue that is not effectively terminal
/// (`total − done − rejected`). The `done`/`total` ratio and `percent` (rounded,
/// `0` when `total` is `0`) measure delivery, i.e. `done` against `total`.
pub type StateRollup = ListEnvelope<ByStateKey, StateCount, RollupTotals>;

/// Delivery tallies of a [`StateRollup`] beside its `by_state` buckets.
#[derive(Debug, Serialize, JsonSchema)]
pub struct RollupTotals {
    /// Total issues aggregated.
    pub total: usize,
    /// Issues in `Done`.
    pub done: usize,
    /// Issues in `Rejected` (terminal but not delivered).
    pub rejected: usize,
    /// Non-terminal issues (`total − done − rejected`).
    pub open: usize,
    /// `round(100 * done / total)`, or `0` when `total` is `0`.
    pub percent: u32,
}

impl ListEnvelope<ByStateKey, StateCount, RollupTotals> {
    /// Aggregate a slice of issues into the counts-by-state rollup.
    ///
    /// `by_state` is [`count_by_state`](crate::domain::queries::count_by_state)
    /// (every variant, zero-count states kept); the [`RollupTotals`] follow the
    /// effective-terminal semantics documented on the type, folding an
    /// `Archived` issue into its pre-archive terminal origin
    /// ([`Issue::effective_terminal_state`]).
    pub fn from_issues(issues: &[Issue]) -> Self {
        let by_state: Vec<StateCount> = crate::domain::queries::count_by_state(issues)
            .into_iter()
            .map(|(state, count)| StateCount { state, count })
            .collect();

        let total = issues.len();
        // Delivery accounting folds by effective terminal state: an issue archived
        // from Done counts as delivered, one archived from Rejected as rejected,
        // so a fully-delivered-then-archived container still reports 100%.
        let done = issues
            .iter()
            .filter(|i| i.effective_terminal_state() == Some(State::Done))
            .count();
        let rejected = issues
            .iter()
            .filter(|i| i.effective_terminal_state() == Some(State::Rejected))
            .count();
        let open = total - done - rejected;
        let percent = if total == 0 {
            0
        } else {
            ((done as f64 / total as f64) * 100.0).round() as u32
        };

        Self::with_extras(
            by_state,
            RollupTotals {
                total,
                done,
                rejected,
                open,
                percent,
            },
        )
    }
}

/// Additional selections for the visible issue listing; selections are AND-combined.
#[derive(Default)]
pub struct ListingOptions {
    pub closed: bool,
    pub strategic: bool,
    pub no_dependencies: bool,
}

/// Query, search, and event-log operations of a [`CommandExecutor`].
pub struct QueryOps<'a, S: IssueStore> {
    pub(super) exec: &'a CommandExecutor<S>,
}

impl<S: IssueStore> CommandExecutor<S> {
    /// The query family.
    pub fn queries(&self) -> QueryOps<'_, S> {
        QueryOps { exec: self }
    }
}

impl<S: IssueStore> QueryOps<'_, S> {
    pub fn query_blocked(
        &self,
    ) -> Result<Vec<(Issue, Vec<crate::domain::queries::BlockingReason>)>> {
        let issues = self.exec.storage.list_issues()?;
        Ok(crate::domain::queries::query_blocked(&issues))
    }

    /// Complete issue input for graph captures, including hidden states.
    pub fn capture_issues(&self) -> Result<Vec<Issue>> {
        self.exec.storage.list_issues()
    }

    /// List visible issues matching every field and selection filter.
    pub fn list_issues(
        &self,
        filter: AllFilter<'_>,
        selection: ListingOptions,
    ) -> Result<Vec<Issue>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        filter
            .labels
            .iter()
            .try_for_each(|pattern| crate::labels::validate_label_pattern(pattern))?;
        let mut issues = self.capture_issues()?;
        if selection.closed {
            issues = crate::domain::queries::query_closed(&issues);
        }
        if selection.strategic {
            let declarations = self.exec.captured_declarations()?;
            let namespaces = declarations.namespaces();
            let types = namespaces.strategic_types.as_deref().unwrap_or_default();
            issues = crate::domain::queries::query_strategic(&issues, types);
        }
        if selection.no_dependencies {
            let refs = issues.iter().collect::<Vec<_>>();
            issues = crate::graph::DependencyGraph::new(&refs)
                .get_roots()
                .into_iter()
                .cloned()
                .collect();
        }
        Ok(query_listing(&issues, filter))
    }

    /// Query available work, narrowed by every supplied field filter.
    pub fn query_available(&self, filter: AllFilter<'_>) -> Result<Vec<Issue>> {
        filter
            .labels
            .iter()
            .try_for_each(|pattern| crate::labels::validate_label_pattern(pattern))?;
        let issues = self.exec.storage.list_issues()?;
        let available = crate::domain::queries::query_available(
            &issues,
            crate::domain::queries::AvailableFilter::default(),
        );
        Ok(query_all(&available, filter))
    }

    /// Query blocked issues, narrowed by every supplied field filter.
    pub fn query_blocked_filtered(
        &self,
        filter: AllFilter<'_>,
    ) -> Result<Vec<(Issue, Vec<crate::domain::queries::BlockingReason>)>> {
        filter
            .labels
            .iter()
            .try_for_each(|pattern| crate::labels::validate_label_pattern(pattern))?;
        let matches = query_listing(&self.capture_issues()?, filter);
        let ids: std::collections::HashSet<_> = matches.iter().map(|issue| &issue.id).collect();
        Ok(self
            .query_blocked()?
            .into_iter()
            .filter(|(issue, _)| ids.contains(&issue.id))
            .collect())
    }

    /// Aggregate filtered issues into the counts-by-state
    /// [`StateRollup`] behind `jit query count --by
    /// state`.
    ///
    /// Every supplied field filter narrows the bucket. Label patterns use the
    /// same validation as [`Self::list_issues`].
    ///
    /// # Examples
    ///
    /// ```
    /// use jit::commands::CommandExecutor;
    /// use jit::domain::{Priority, State};
    /// use jit::storage::InMemoryStorage;
    ///
    /// let storage = InMemoryStorage::new();
    /// storage.add_data_file("config.toml", "");
    /// let layout = storage.repository_layout();
    /// let executor = CommandExecutor::new(storage).with_layout(layout).unwrap();
    /// let done = executor
    ///     .issues().create_issue("Shipped".into(), String::new(), Priority::Normal,
    ///         vec![], vec![], None, None, None, false)
    ///     .unwrap().issue.id;
    /// executor
    ///     .issues().create_issue("Todo".into(), String::new(), Priority::Normal,
    ///         vec![], vec![], None, None, None, false)
    ///     .unwrap();
    /// executor
    ///     .issues().update_issue(&done, None, None, None, Some(State::Done),
    ///         vec![], vec![], None, None, false)
    ///     .unwrap();
    ///
    /// // No filters aggregates the whole repository.
    /// let rollup = executor.queries().query_count_by_state(Default::default(), None).unwrap();
    /// assert_eq!(rollup.extras.total, 2);
    /// assert_eq!(rollup.extras.done, 1);
    /// assert_eq!(rollup.extras.percent, 50);
    /// // Every lifecycle state has a bucket, zero-count states included.
    /// assert_eq!(rollup.items.len(), State::ALL.len());
    /// ```
    pub fn query_count_by_state(
        &self,
        filter: AllFilter<'_>,
        container: Option<&IssueId>,
    ) -> Result<crate::commands::StateRollup> {
        filter
            .labels
            .iter()
            .try_for_each(|pattern| crate::labels::validate_label_pattern(pattern))?;
        let issues = self.exec.storage.list_issues()?;
        let scoped = match container {
            Some(id) => {
                let index = crate::domain::queries::IdIndex::new(&issues);
                let container = index.get(&issues, id).ok_or_else(|| {
                    crate::errors::NotFoundError::new(format!("Issue not found: {id}"))
                })?;
                container
                    .dependencies
                    .iter()
                    .filter_map(|id| index.get(&issues, id).cloned())
                    .collect()
            }
            None => issues,
        };
        Ok(crate::commands::StateRollup::from_issues(&query_all(
            &scoped, filter,
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listing_fixture() -> CommandExecutor<crate::storage::InMemoryStorage> {
        use crate::commands::test_helpers::seed_issue;
        let storage = crate::storage::InMemoryStorage::new();
        let mut done = crate::test_utils::fixture_issue("Delivered".into(), String::new());
        done.state = State::Done;
        done.labels = vec!["type:epic".into()];
        let mut pending = crate::test_utils::fixture_issue("Pending".into(), String::new());
        pending.dependencies = vec![done.id.clone()];
        let mut archived = done.clone();
        archived.id = crate::domain::identity::IssueId::from_uuid(uuid::Uuid::new_v4());
        archived.state = State::Archived;
        archived.archived_from = Some(State::Done);
        [done, pending, archived]
            .into_iter()
            .for_each(|issue| seed_issue(&storage, issue));
        crate::commands::test_helpers::memory_executor_declaring(storage,
            crate::commands::test_helpers::MemoryDeclarations {
                config: Some("[type_hierarchy]\ntypes = { task = 3, epic = 2, milestone = 1 }\nstrategic_types = [\"epic\", \"milestone\"]\n"),
                ..Default::default()
            })
    }

    #[test]
    fn test_list_issues_closed_matches_terminal_query_and_listing_visibility() {
        let executor = listing_fixture();
        let issues = executor.storage.list_issues().unwrap();
        let expected = query_listing(
            &crate::domain::queries::query_closed(&issues),
            AllFilter::default(),
        );
        assert_eq!(
            executor
                .queries()
                .list_issues(
                    AllFilter::default(),
                    ListingOptions {
                        closed: true,
                        ..Default::default()
                    }
                )
                .unwrap(),
            expected
        );
    }

    fn strategic_listing_fixture(
        strategic_types: Option<&str>,
    ) -> CommandExecutor<crate::storage::InMemoryStorage> {
        let storage = crate::storage::InMemoryStorage::new();
        ["portfolio", "stream", "checkpoint", "action"]
            .into_iter()
            .for_each(|type_name| {
                let mut issue = crate::test_utils::fixture_issue(type_name.into(), String::new());
                issue.labels = vec![format!("type:{type_name}")];
                crate::commands::test_helpers::seed_issue(&storage, issue);
            });
        let config = format!(
            "[type_hierarchy]\ntypes = {{ portfolio = 1, stream = 2, checkpoint = 3, action = 4 }}\n{}",
            strategic_types.unwrap_or_default()
        );
        crate::commands::test_helpers::memory_executor_declaring(
            storage,
            crate::commands::test_helpers::MemoryDeclarations {
                config: Some(&config),
                ..Default::default()
            },
        )
    }

    #[test]
    fn test_list_issues_strategic_selects_only_declared_types_below_top_two_levels() {
        let executor = strategic_listing_fixture(Some("strategic_types = [\"checkpoint\"]\n"));
        let expected = executor
            .storage
            .list_issues()
            .unwrap()
            .into_iter()
            .filter(|issue| issue.labels.contains(&"type:checkpoint".into()))
            .collect::<Vec<_>>();
        assert_eq!(
            executor
                .queries()
                .list_issues(
                    AllFilter::default(),
                    ListingOptions {
                        strategic: true,
                        ..Default::default()
                    }
                )
                .unwrap(),
            expected
        );
    }

    #[test]
    fn test_list_issues_strategic_without_declared_types_selects_nothing() {
        let executor = strategic_listing_fixture(None);
        assert!(executor
            .queries()
            .list_issues(
                AllFilter::default(),
                ListingOptions {
                    strategic: true,
                    ..Default::default()
                }
            )
            .unwrap()
            .is_empty());
    }

    #[test]
    fn test_list_issues_without_dependencies_including_archived_matches_graph_roots() {
        let executor = listing_fixture();
        let issues = executor.storage.list_issues().unwrap();
        let refs = issues.iter().collect::<Vec<_>>();
        let roots = crate::graph::DependencyGraph::new(&refs)
            .get_roots()
            .into_iter()
            .cloned()
            .collect::<Vec<_>>();
        let ids = |issues: Vec<Issue>| {
            issues
                .into_iter()
                .map(|issue| issue.id)
                .collect::<std::collections::BTreeSet<_>>()
        };
        let expected = roots;
        assert_eq!(
            ids(executor
                .queries()
                .list_issues(
                    AllFilter {
                        include_archived: true,
                        ..Default::default()
                    },
                    ListingOptions {
                        no_dependencies: true,
                        ..Default::default()
                    }
                )
                .unwrap()),
            ids(expected)
        );
    }

    #[test]
    fn test_query_count_by_state_container_counts_only_direct_children() {
        let executor = listing_fixture();
        let issues = executor.storage.list_issues().unwrap();
        let container = issues
            .iter()
            .find(|issue| !issue.dependencies.is_empty())
            .unwrap();
        let mut child = issues
            .iter()
            .find(|issue| container.dependencies.contains(&issue.id))
            .unwrap()
            .clone();
        let grandchild = crate::test_utils::fixture_issue("Grandchild".into(), String::new());
        child.dependencies = vec![grandchild.id.clone()];
        crate::commands::test_helpers::seed_issue(&executor.storage, grandchild);
        crate::commands::test_helpers::seed_issue(&executor.storage, child);
        let rollup = executor
            .queries()
            .query_count_by_state(AllFilter::default(), Some(&container.id))
            .unwrap();
        assert_eq!(
            (
                rollup.extras.done,
                rollup.extras.total,
                rollup.extras.percent
            ),
            (1, 1, 100)
        );
        assert!(executor
            .queries()
            .query_count_by_state(
                AllFilter::default(),
                Some(&crate::domain::identity::IssueId::from_uuid(
                    uuid::Uuid::new_v4()
                ))
            )
            .is_err());
    }

    #[test]
    fn test_query_available_delegates_filters_to_domain() {
        let executor =
            crate::commands::test_helpers::memory_executor(crate::storage::InMemoryStorage::new());
        let mut issue = crate::test_utils::fixture_issue("Available".to_string(), String::new());
        issue.state = State::Ready;
        issue.priority = Priority::High;
        issue.labels = vec!["component:api".to_string()];
        let id = issue.id.clone();
        crate::commands::test_helpers::seed_issue(&executor.storage, issue);
        let result = executor
            .queries()
            .query_available(AllFilter {
                priority: Some(Priority::High),
                labels: &["component:api".to_string()],
                ..AllFilter::default()
            })
            .unwrap();
        assert_eq!(result.iter().map(|i| &i.id).collect::<Vec<_>>(), [&id]);
        assert!(executor
            .queries()
            .query_available(AllFilter {
                priority: Some(Priority::Low),
                labels: &["component:api".to_string()],
                ..AllFilter::default()
            })
            .unwrap()
            .is_empty());
        assert!(executor
            .queries()
            .query_available(AllFilter {
                priority: None,
                labels: &["component:web".to_string()],
                ..AllFilter::default()
            })
            .unwrap()
            .is_empty());
        assert!(executor
            .queries()
            .query_available(AllFilter {
                priority: None,
                labels: &["invalid".to_string()],
                ..AllFilter::default()
            })
            .is_err());
    }
}
