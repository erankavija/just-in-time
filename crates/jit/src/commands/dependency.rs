//! Dependency graph operations

use super::*;
use crate::domain::identity::{IssueId, IssueIdPrefix};
use crate::domain::queries::{IssueIndex, IssueView};
use crate::errors::DependencyBatchRejectedError;
use crate::repository_state::{finalize, MutationIntent};
use crate::storage::IssueNotFoundError;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A dependency mutation over resolved issue identities.
#[derive(Clone)]
enum CapturedDependencyMutation {
    Batch {
        issue_id: IssueId,
        dependency_ids: Vec<IssueId>,
    },
    RemoveSingle {
        issue_id: IssueId,
        dependency_id: IssueId,
    },
    RemoveBatch {
        issue_id: IssueId,
        dependency_ids: Vec<IssueId>,
    },
}

enum CapturedDependencyOutcome {
    Batch(DependenciesAddResult),
    RemovedSingle { warning: Option<String> },
    RemovedBatch(DependenciesRemoveResult),
}

struct DerivedDependencyMutation {
    outcome: CapturedDependencyOutcome,
    intents: Vec<MutationIntent>,
    error_after_apply: Option<crate::errors::TransitionBlockedError>,
}

/// A dependency edge: `from` depends on `to`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, schemars::JsonSchema)]
pub struct DependencyEdge {
    pub from: IssueId,
    pub to: IssueId,
}

/// A requested edge the graph already implies, left unwritten.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImpliedDependency {
    pub edge: DependencyEdge,
    /// The dependency path from `edge.from` to `edge.to` that implies the edge.
    pub path: Vec<IssueId>,
}

impl ImpliedDependency {
    /// The reason an edge was skipped, naming `path` with each id as `name` renders it.
    pub fn reason_with<T: std::fmt::Display>(&self, name: impl Fn(&IssueId) -> T) -> String {
        let path: Vec<_> = self.path.iter().map(|id| name(id).to_string()).collect();
        format!("implied by {}", path.join(" → "))
    }
}

/// Result of adding multiple dependencies.
///
/// [`add_dependencies`](GraphOps::add_dependencies) returns this only when every
/// requested edge validated. A batch with any rejected edge instead returns
/// `Err(`[`DependencyBatchRejectedError`]`)` and publishes nothing.
#[derive(Debug, Default, Serialize)]
pub struct DependenciesAddResult {
    pub added: Vec<IssueId>,
    pub already_exist: Vec<IssueId>,
    /// Requested edges the graph already implies.
    pub implied: Vec<ImpliedDependency>,
    /// Existing edges the added edges made redundant, removed in the same publication.
    pub reduced: Vec<DependencyEdge>,
    #[serde(skip)]
    pub warnings: Vec<String>,
}

/// Result of removing multiple dependencies
#[derive(Debug, Default, Serialize)]
pub struct DependenciesRemoveResult {
    pub removed: Vec<IssueId>,
    pub not_found: Vec<IssueId>,
    #[serde(skip)]
    pub warnings: Vec<String>,
}

impl<S: IssueStore> GraphOps<'_, S> {
    /// Resolve a requested batch, aggregating resolution failures before graph validation.
    pub fn add_requested_dependencies(
        &self,
        from_id: &IssueId,
        requested: &[String],
    ) -> Result<DependenciesAddResult>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let resolve = |id: &str| self.exec.issues().resolve_issue_id(&id.parse()?);
        let (resolved, rejected): (Vec<_>, Vec<_>) = requested
            .iter()
            .map(|id| (id, resolve(id)))
            .partition(|(_, result)| result.is_ok());
        if rejected.is_empty() {
            let resolved = resolved
                .into_iter()
                .map(|(_, result)| result)
                .collect::<Result<Vec<_>>>()?;
            self.add_dependencies(from_id, &resolved)
        } else {
            Err(crate::errors::DependencyBatchRejectedError::new(
                from_id.clone(),
                rejected
                    .into_iter()
                    .filter_map(|(id, result)| result.err().map(|error| (id.clone(), error)))
                    .collect(),
            )
            .into())
        }
    }

    /// Resolve requested prefixes against stored edges, including edges whose
    /// target records are absent after an external edit or merge. Repeated
    /// targets match only edges no earlier target named; unmatched text is retained.
    pub fn remove_requested_dependencies(
        &self,
        from_id: &IssueId,
        requested: &[String],
    ) -> Result<(DependenciesRemoveResult, Vec<String>)>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let prefixes = requested
            .iter()
            .map(|id| id.parse::<IssueIdPrefix>())
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let stored = self.exec.storage.load_issue(from_id)?.dependencies;
        let (matched, unmatched) = prefixes.into_iter().try_fold(
            (Vec::new(), Vec::new()),
            |(mut matched, mut unmatched): (Vec<IssueId>, Vec<String>), prefix| {
                let remaining = stored
                    .iter()
                    .filter(|id| !matched.contains(id))
                    .cloned()
                    .collect::<Vec<_>>();
                match crate::storage::resolve_dependency_id(&prefix, &remaining) {
                    Ok(id) => matched.push(id),
                    Err(error) if error.is::<crate::storage::IssueNotFoundError>() => {
                        unmatched.push(prefix.as_str().to_string())
                    }
                    Err(error) => return Err(error),
                }
                Ok((matched, unmatched))
            },
        )?;
        Ok((self.remove_dependencies(from_id, &matched)?, unmatched))
    }

    /// Remove a dependency from an issue.
    ///
    /// Returns warnings (e.g., lease warnings) if any.
    pub fn remove_dependency(&self, issue_id: &IssueId, dep_id: &IssueId) -> Result<Vec<String>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        match self.exec.publish_captured_dependency_mutation(
            CapturedDependencyMutation::RemoveSingle {
                issue_id: issue_id.clone(),
                dependency_id: dep_id.clone(),
            },
        )? {
            CapturedDependencyOutcome::RemovedSingle { warning } => {
                Ok(warning.into_iter().collect())
            }
            _ => unreachable!("single removal returns a single-removal outcome"),
        }
    }

    /// Add multiple dependencies atomically, keeping the graph transitively reduced.
    ///
    /// Validates the requested edges together. Any rejection names all
    /// offending targets in request order and publishes no records or events.
    /// Implied requests are skipped, and existing edges the added edges bypass
    /// are removed in the same publication.
    pub fn add_dependencies(
        &self,
        issue_id: &IssueId,
        dep_ids: &[IssueId],
    ) -> Result<DependenciesAddResult>
    where
        S: crate::storage::RepositoryStateStore,
    {
        if dep_ids.is_empty() {
            return Err(anyhow!("Must provide at least one dependency"));
        }
        match self
            .exec
            .publish_captured_dependency_mutation(CapturedDependencyMutation::Batch {
                issue_id: issue_id.clone(),
                dependency_ids: dep_ids.to_vec(),
            })? {
            CapturedDependencyOutcome::Batch(result) => Ok(result),
            _ => unreachable!("batch dependency request returns a batch outcome"),
        }
    }
}

impl<S: IssueStore> CommandExecutor<S> {
    /// Capture the complete active issue graph and publish one dependency mutation.
    ///
    /// The issues listing is the sole discovery authority. The second phase captures every
    /// issue record, the complete issues-directory listing, and the event log;
    /// semantic derivation reads only that closed image. A conflict restarts both
    /// phases in a fresh mutation session while reusing one mutation context.
    fn publish_captured_dependency_mutation(
        &self,
        request: CapturedDependencyMutation,
    ) -> Result<CapturedDependencyOutcome>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let request = match request {
            removal @ (CapturedDependencyMutation::RemoveSingle { .. }
            | CapturedDependencyMutation::RemoveBatch { .. }) => {
                return self.publish_captured_dependency_removal(removal)
            }
            request => request,
        };
        let layout = self.require_layout()?;
        let context = super::production_mutation_context();

        with_mutation_attempts("dependency mutation", || {
            let claims_guard = claims_mutation_guard(self.require_worktree_paths()?)?;
            let mut session = self.storage.open_mutation_session(layout.clone())?;
            let Some(base) = self.capture_mutation_base(session.as_mut(), &[], &[])? else {
                return Ok(AttemptOutcome::Retry);
            };
            let (image, issues) = (&base.image, &base.issues);
            let CapturedDependencyMutation::Batch {
                issue_id,
                dependency_ids,
            } = &request
            else {
                unreachable!("removals use the captured removal coordinator");
            };
            let index = IssueIndex::new(issues);
            let source = index
                .get(issue_id)
                .ok_or_else(|| IssueNotFoundError::new(issue_id.clone()))?;
            let graph = super::CapturedGraphEvidence::capture(
                base.declarations()?,
                image,
                issues,
                &context,
            )?;
            let warnings = refuse_foreign_leases_held(
                graph.declarations.config().enforcement_mode(),
                std::slice::from_ref(issue_id),
                claims_guard.as_ref(),
            )?;
            let mut derived =
                derive_batch_dependency_add(index.view(), source, dependency_ids, &graph)?;
            if let CapturedDependencyOutcome::Batch(result) = &mut derived.outcome {
                result.warnings = warnings;
            }
            if derived.intents.is_empty() {
                return match derived.error_after_apply {
                    Some(error) => Err(error.into()),
                    None => Ok(AttemptOutcome::Done(derived.outcome)),
                };
            }
            let plan = finalize(&layout, image, &context, &derived.intents, None)?;
            if let AttemptOutcome::Retry = classify_apply(session.apply(&plan), ())? {
                return Ok(AttemptOutcome::Retry);
            }
            match derived.error_after_apply {
                Some(error) => Err(error.into()),
                None => Ok(AttemptOutcome::Done(derived.outcome)),
            }
        })
    }

    fn publish_captured_dependency_removal(
        &self,
        request: CapturedDependencyMutation,
    ) -> Result<CapturedDependencyOutcome>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let layout = self.require_layout()?;
        let context = super::production_mutation_context();
        with_mutation_attempts("dependency removal", || {
            // Claims coordination precedes the session that resolves and publishes removal.
            let claims_guard = claims_mutation_guard(self.require_worktree_paths()?)?;
            let mut session = self.storage.open_mutation_session(layout.clone())?;
            let Some(base) = self.capture_mutation_base(session.as_mut(), &[], &[])? else {
                return Ok(AttemptOutcome::Retry);
            };
            let (image, issues) = (&base.image, &base.issues);
            let graph = super::CapturedGraphEvidence::capture(
                base.declarations()?,
                image,
                issues,
                &context,
            )?;
            let resolved_request: CapturedDependencyMutation = match &request {
                CapturedDependencyMutation::RemoveSingle {
                    issue_id,
                    dependency_id,
                } => CapturedDependencyMutation::RemoveSingle {
                    issue_id: super::require_issue_in_capture(issues, issue_id)?,
                    dependency_id: dependency_id.clone(),
                },
                CapturedDependencyMutation::RemoveBatch {
                    issue_id,
                    dependency_ids,
                } => CapturedDependencyMutation::RemoveBatch {
                    issue_id: issue_id.clone(),
                    dependency_ids: dependency_ids.clone(),
                },
                _ => unreachable!("removal coordinator receives only removals"),
            };
            let (CapturedDependencyMutation::RemoveSingle {
                issue_id: resolved_id,
                ..
            }
            | CapturedDependencyMutation::RemoveBatch {
                issue_id: resolved_id,
                ..
            }) = &resolved_request
            else {
                unreachable!("removal coordinator receives only removals");
            };
            let warning = refuse_foreign_leases_held(
                graph.declarations.config().enforcement_mode(),
                std::slice::from_ref(resolved_id),
                claims_guard.as_ref(),
            )?
            .into_iter()
            .next();
            let derived = derive_dependency_removal(issues, &resolved_request, warning, &graph)?;
            if derived.intents.is_empty() {
                return match derived.error_after_apply {
                    Some(error) => Err(error.into()),
                    None => Ok(AttemptOutcome::Done(derived.outcome)),
                };
            }
            let plan = finalize(&layout, image, &context, &derived.intents, None)?;
            if let AttemptOutcome::Retry = classify_apply(session.apply(&plan), ())? {
                return Ok(AttemptOutcome::Retry);
            }
            match derived.error_after_apply {
                Some(error) => Err(error.into()),
                None => Ok(AttemptOutcome::Done(derived.outcome)),
            }
        })
    }
}

impl<S: IssueStore> GraphOps<'_, S> {
    /// Remove the stored dependencies `dep_ids` from `issue_id`.
    ///
    /// Each id is compared exactly with `issue_id`'s stored dependencies,
    /// without resolving its target record. This lets callers remove edges
    /// whose targets are absent after an external edit or merge. An id not
    /// stored, or repeated after its removal, is reported as not found.
    pub fn remove_dependencies(
        &self,
        issue_id: &IssueId,
        dep_ids: &[IssueId],
    ) -> Result<DependenciesRemoveResult>
    where
        S: crate::storage::RepositoryStateStore,
    {
        if dep_ids.is_empty() {
            return Ok(DependenciesRemoveResult::default());
        }
        match self.exec.publish_captured_dependency_mutation(
            CapturedDependencyMutation::RemoveBatch {
                issue_id: issue_id.clone(),
                dependency_ids: dep_ids.to_vec(),
            },
        )? {
            CapturedDependencyOutcome::RemovedBatch(result) => Ok(result),
            _ => unreachable!("batch removal returns a batch-removal outcome"),
        }
    }
}

fn captured_issue<'a>(issues: &'a [Issue], id: &IssueId) -> Result<&'a Issue> {
    issues
        .iter()
        .find(|issue| &issue.id == id)
        .ok_or_else(|| IssueNotFoundError::new(id.clone()).into())
}

fn derive_dependency_removal(
    issues: &[Issue],
    request: &CapturedDependencyMutation,
    warning: Option<String>,
    graph: &super::CapturedGraphEvidence<'_>,
) -> Result<DerivedDependencyMutation> {
    let (source_id, removed, outcome) = match request {
        CapturedDependencyMutation::RemoveSingle {
            issue_id,
            dependency_id,
        } => {
            let issue = captured_issue(issues, issue_id)?;
            let removed = if issue.dependencies.contains(dependency_id) {
                vec![dependency_id.clone()]
            } else {
                Vec::new()
            };
            (
                issue_id.clone(),
                removed,
                CapturedDependencyOutcome::RemovedSingle { warning },
            )
        }
        CapturedDependencyMutation::RemoveBatch {
            issue_id,
            dependency_ids,
        } => {
            let issue = captured_issue(issues, issue_id)?;
            let mut result = DependenciesRemoveResult {
                warnings: warning.into_iter().collect(),
                ..Default::default()
            };
            for id in dependency_ids {
                if issue.dependencies.contains(id) && !result.removed.contains(id) {
                    result.removed.push(id.clone());
                } else {
                    result.not_found.push(id.clone());
                }
            }
            (
                issue_id.clone(),
                result.removed.clone(),
                CapturedDependencyOutcome::RemovedBatch(result),
            )
        }
        _ => unreachable!("removal derivation receives only removals"),
    };
    if removed.is_empty() {
        return Ok(DerivedDependencyMutation {
            outcome,
            intents: Vec::new(),
            error_after_apply: None,
        });
    }

    let mut issue = captured_issue(issues, &source_id)?.clone();
    issue
        .dependencies
        .retain(|dependency| !removed.contains(dependency));
    let mut candidate = issues.to_vec();
    *candidate
        .iter_mut()
        .find(|candidate| candidate.id == source_id)
        .ok_or_else(|| IssueNotFoundError::new(source_id.clone()))? = issue.clone();
    let readiness =
        super::derive_readiness_intents(issues, &candidate, graph, ReadinessScope::Affected)?;
    let intents = (!readiness.corrects(&source_id))
        .then(|| MutationIntent::UpdateIssue {
            issue: Box::new(issue),
        })
        .into_iter()
        .chain(std::iter::once(MutationIntent::RecordEvent {
            phase: 1,
            event: Box::new(EventBody::draft_issue_updated(
                source_id,
                "dependency-remove".to_string(),
                vec!["dependencies".to_string()],
            )),
        }))
        .chain(readiness.intents)
        .collect();
    Ok(DerivedDependencyMutation {
        outcome,
        intents,
        error_after_apply: readiness.error_after_apply,
    })
}

fn derive_batch_dependency_add(
    view: IssueView<'_>,
    source: &Issue,
    dependency_ids: &[IssueId],
    graph: &super::CapturedGraphEvidence<'_>,
) -> Result<DerivedDependencyMutation> {
    let DependencyEdits {
        result,
        source: changed_source,
        mut reduced,
        mut events,
    } = derive_dependency_edits(view, source, dependency_ids)?;
    if let Some(mut issue) = changed_source {
        order_dependency_ids(&mut issue.dependencies);
        events.push((2, dependency_add_event(&issue.id)));
        reduced.push(issue);
    }
    let mut intents: Vec<_> = events
        .into_iter()
        .map(|(phase, event)| MutationIntent::RecordEvent {
            phase,
            event: Box::new(event),
        })
        .collect();
    let readiness = super::derive_dependent_readiness(view, &reduced, &[], graph)?;
    intents.extend(
        reduced
            .into_iter()
            .filter(|issue| !readiness.corrects(&issue.id))
            .map(|issue| MutationIntent::UpdateIssue {
                issue: Box::new(issue),
            }),
    );
    intents.extend(readiness.intents);
    Ok(DerivedDependencyMutation {
        outcome: CapturedDependencyOutcome::Batch(result),
        intents,
        error_after_apply: readiness.error_after_apply,
    })
}

/// The one derivation of a dependency add, shared by every edge writer.
///
/// `result` reports the request; `source` is the changed source record, and
/// `reduced` the other records whose shadowed edges were dropped, with their
/// `events`.
pub(crate) struct DependencyEdits {
    pub(crate) result: DependenciesAddResult,
    pub(crate) source: Option<Issue>,
    pub(crate) reduced: Vec<Issue>,
    pub(crate) events: Vec<(u8, EventBody)>,
}

/// Derive the edits that add `dependency_ids` to `source` and keep the graph
/// transitively reduced: implied requests are skipped with their implying path,
/// and existing edges the new edges bypass are removed. Redundancy the request
/// did not cause is left in place. A missing target or a cycle rejects the
/// whole request.
pub(crate) fn derive_dependency_edits(
    view: IssueView<'_>,
    source: &Issue,
    dependency_ids: &[IssueId],
) -> Result<DependencyEdits> {
    let mut result = DependenciesAddResult::default();
    let mut seen: HashSet<_> = source.dependencies.iter().collect();
    let mut targets = Vec::new();
    let mut rejected = HashMap::new();
    for (ordinal, id) in dependency_ids.iter().enumerate() {
        if view.get(id).is_none() {
            rejected.insert(ordinal, IssueNotFoundError::new(id.clone()).into());
        } else if seen.insert(id) {
            targets.push((ordinal, id));
        } else {
            result.already_exist.push(id.clone());
        }
    }

    let requested: Vec<_> = targets.iter().map(|(_, id)| *id).collect();
    let effects = view.dependency_add_effects(&source.id, &requested);
    let mut removals = BTreeMap::<IssueId, BTreeSet<IssueId>>::new();
    for ((ordinal, id), effect) in targets.into_iter().zip(effects) {
        match effect {
            Err(error) => {
                rejected.insert(ordinal, error.into());
            }
            Ok(effect) => {
                match effect.implied_by {
                    Some(path) => result.implied.push(ImpliedDependency {
                        edge: DependencyEdge {
                            from: source.id.clone(),
                            to: id.clone(),
                        },
                        path,
                    }),
                    None => result.added.push(id.clone()),
                }
                for (from, to) in effect.shadowed {
                    removals.entry(from).or_default().insert(to);
                }
            }
        }
    }
    if !rejected.is_empty() {
        return Err(DependencyBatchRejectedError::new(
            source.id.clone(),
            dependency_ids
                .iter()
                .enumerate()
                .filter_map(|(ordinal, id)| {
                    rejected.remove(&ordinal).map(|err| (id.to_string(), err))
                })
                .collect(),
        )
        .into());
    }
    result.reduced = removals
        .iter()
        .flat_map(|(from, targets)| {
            targets.iter().map(|to| DependencyEdge {
                from: from.clone(),
                to: to.clone(),
            })
        })
        .collect();

    let mut reduced = Vec::new();
    let mut events = Vec::new();
    let source_removals = removals.remove(&source.id).unwrap_or_default();
    let source = (!result.added.is_empty() || !source_removals.is_empty()).then(|| {
        let mut issue = source.clone();
        issue
            .dependencies
            .retain(|id| !source_removals.contains(id));
        issue.dependencies.extend(result.added.iter().cloned());
        issue
    });
    for (id, removed) in removals {
        let mut issue = view
            .get(&id)
            .ok_or_else(|| IssueNotFoundError::new(id))?
            .clone();
        let event = drop_shadowed_dependencies(&mut issue, &removed);
        reduced.push(issue);
        events.push((3, event));
    }

    Ok(DependencyEdits {
        result,
        source,
        reduced,
        events,
    })
}

/// The edge report of a completed multi-edge write, stated over the published
/// graph: each implied edge still unwritten, with its implying path there, and
/// each edge present before the write that a reduction removed.
pub(super) fn report_edge_writes(
    before: IssueView<'_>,
    after: IssueView<'_>,
    implied: Vec<DependencyEdge>,
    reduced: BTreeSet<DependencyEdge>,
) -> Result<DependenciesAddResult> {
    let has_edge = |view: IssueView<'_>, edge: &DependencyEdge| {
        view.present_dependencies(&edge.from)
            .any(|to| to == &edge.to)
    };
    let mut seen = BTreeSet::new();
    let implied = implied
        .into_iter()
        .filter(|edge| !has_edge(after, edge) && seen.insert(edge.clone()))
        .map(|edge| {
            let path = after.implying_path(&edge.from, &edge.to).ok_or_else(|| {
                anyhow!(
                    "internal error: skipped edge {} → {} is not implied by the written graph",
                    edge.from,
                    edge.to
                )
            })?;
            Ok(ImpliedDependency { edge, path })
        })
        .collect::<Result<_>>()?;
    Ok(DependenciesAddResult {
        implied,
        reduced: reduced
            .into_iter()
            .filter(|edge| has_edge(before, edge) && !has_edge(after, edge))
            .collect(),
        ..Default::default()
    })
}

/// Add `from → to` to a candidate graph through [`derive_dependency_edits`],
/// recording its events. A new edge keeps declaration order; a reduction
/// publishes the surviving ids and the removed ids in id order.
pub(super) fn add_candidate_edge(
    issues: &mut IssueIndex<'_>,
    from: &IssueId,
    to: &IssueId,
    events: &mut Vec<(u8, EventBody)>,
) -> Result<DependenciesAddResult> {
    let source = issues
        .get(from)
        .ok_or_else(|| IssueNotFoundError::new(from.clone()))?;
    let edits = derive_dependency_edits(issues.view(), source, std::slice::from_ref(to))?;
    if edits.result.already_exist.is_empty() {
        events.push((2, dependency_add_event(from)));
    }
    if let Some(mut changed) = edits.source {
        if changed.dependencies.len() < source.dependencies.len() + edits.result.added.len() {
            order_dependency_ids(&mut changed.dependencies);
        }
        issues.replace(changed);
    } else if !edits.result.implied.is_empty() && !source.dependencies.is_sorted() {
        let mut changed = source.clone();
        order_dependency_ids(&mut changed.dependencies);
        issues.replace(changed);
    }
    for mut issue in edits.reduced {
        order_dependency_ids(&mut issue.dependencies);
        issues.replace(issue);
    }
    events.extend(edits.events.into_iter().map(|(phase, mut event)| {
        if let EventBody::DependencyReduced { removed_deps, .. } = &mut event {
            order_dependency_ids(removed_deps);
        }
        (phase, event)
    }));
    Ok(edits.result)
}

/// Restore persisted dependency order in linear time.
/// Canonical UUIDs have fixed width; each stable bucket pass orders one byte.
pub(super) fn order_dependency_ids(ids: &mut Vec<IssueId>) {
    if ids.is_sorted() {
        return;
    }
    let last = ids.len() - 1;
    if ids[..last].is_sorted() {
        let slot = ids[..last].partition_point(|id| id <= &ids[last]);
        ids[slot..].rotate_right(1);
        return;
    }
    let mut buckets: [Vec<IssueId>; 128] = std::array::from_fn(|_| Vec::new());
    for position in (0..ids[0].as_str().len()).rev() {
        for id in ids.drain(..) {
            buckets[id.as_str().as_bytes()[position] as usize].push(id);
        }
        ids.extend(buckets.iter_mut().flat_map(|bucket| bucket.drain(..)));
    }
}

pub(super) fn dependency_add_event(id: &IssueId) -> EventBody {
    EventBody::draft_issue_updated(
        id.clone(),
        "dependency-add".to_string(),
        vec!["dependencies".to_string()],
    )
}

fn drop_shadowed_dependencies(issue: &mut Issue, shadowed: &BTreeSet<IssueId>) -> EventBody {
    let old_count = issue.dependencies.len();
    let mut removed = Vec::new();
    issue.dependencies.retain(|id| {
        if shadowed.contains(id) {
            removed.push(id.clone());
            false
        } else {
            true
        }
    });
    EventBody::draft_dependency_reduced(
        issue.id.clone(),
        old_count,
        issue.dependencies.len(),
        removed,
    )
}

pub(super) fn derive_reduced_graph_intents(
    issues: &[Issue],
) -> Result<Vec<MutationIntent>, crate::graph::GraphError<IssueId>> {
    let graph = DependencyGraph::new(&issues.iter().collect::<Vec<_>>());
    let ranks = graph.dependency_ranks()?;
    let mut intents = Vec::new();
    for original in issues {
        let reduced: Vec<_> = graph
            .compute_transitive_reduction(&original.id, &ranks)
            .into_iter()
            .map(|node| node.id.clone())
            .collect();
        let mut removed: HashSet<_> = original.dependencies.iter().collect();
        let old_count = removed.len();
        for target in &reduced {
            removed.remove(target);
        }
        if removed.is_empty() && reduced.len() == old_count {
            continue;
        }
        let event = EventBody::draft_dependency_reduced(
            original.id.clone(),
            old_count,
            reduced.len(),
            original
                .dependencies
                .iter()
                .filter(|id| removed.remove(*id))
                .cloned()
                .collect(),
        );
        let mut issue = original.clone();
        issue.dependencies = reduced;
        intents.push(MutationIntent::UpdateIssue {
            issue: Box::new(issue),
        });
        intents.push(MutationIntent::RecordEvent {
            phase: 3,
            event: Box::new(event),
        });
    }
    Ok(intents)
}

#[cfg(test)]
mod captured_tests {
    use super::*;
    use crate::domain::event_catalog::EventTag;
    use crate::storage::{InMemoryStorage, IssueStore, MutationPoint, RepositoryStateStore};
    use crate::test_utils::add_reducing_edge;

    proptest::proptest! {
        #[test]
        fn test_order_dependency_ids_matches_canonical_id_order(
            keys in proptest::collection::vec(proptest::prelude::any::<u128>(), 0..32),
        ) {
            let mut ids: Vec<_> = keys.into_iter().map(crate::test_utils::issue_id).collect();
            let mut expected = ids.clone();
            expected.sort();
            order_dependency_ids(&mut ids);
            proptest::prop_assert_eq!(ids, expected);
        }
    }

    #[test]
    fn test_add_dependencies_strict_refuses_foreign_lease_and_allows_unleased_issue() {
        use crate::commands::test_helpers::{
            plant_foreign_lease, seed_issue, setup_coordinated_with_enforcement,
        };

        let executor = setup_coordinated_with_enforcement("strict");
        let leased_source = crate::test_utils::fixture_issue("leased source".into(), String::new());
        let leased_source_id = leased_source.id.clone();
        let leased_dependency =
            crate::test_utils::fixture_issue("leased dependency".into(), String::new());
        let leased_dependency_id = leased_dependency.id.clone();
        let unleased_source =
            crate::test_utils::fixture_issue("unleased source".into(), String::new());
        let unleased_source_id = unleased_source.id.clone();
        let unleased_dependency =
            crate::test_utils::fixture_issue("unleased dependency".into(), String::new());
        let unleased_dependency_id = unleased_dependency.id.clone();
        [
            leased_source,
            leased_dependency,
            unleased_source,
            unleased_dependency,
        ]
        .into_iter()
        .for_each(|issue| seed_issue(&executor.storage, issue));
        let holder = plant_foreign_lease(&executor, &leased_source_id);

        let error = executor
            .graph()
            .add_dependencies(
                &leased_source_id,
                std::slice::from_ref(&leased_dependency_id),
            )
            .unwrap_err();

        let refusal = error
            .downcast_ref::<crate::errors::ForeignLeaseError>()
            .expect("the strict refusal is a ForeignLeaseError");
        assert_eq!(refusal.leases()[0].issue_id, leased_source_id);
        assert_eq!(refusal.leases()[0].holder, holder);
        assert!(executor
            .storage
            .load_issue(&leased_source_id)
            .unwrap()
            .dependencies
            .is_empty());

        let result =
            add_reducing_edge(&executor, &unleased_source_id, &unleased_dependency_id).unwrap();

        assert!(result.warnings.is_empty());
        assert_eq!(
            executor
                .storage
                .load_issue(&unleased_source_id)
                .unwrap()
                .dependencies,
            [unleased_dependency_id]
        );
    }

    #[test]
    fn test_remove_dependencies_strict_refuses_foreign_lease_and_allows_unleased_issue() {
        use crate::commands::test_helpers::{
            plant_foreign_lease, seed_issue, setup_coordinated_with_enforcement,
        };

        let executor = setup_coordinated_with_enforcement("strict");
        let dependency = crate::test_utils::fixture_issue("dependency".into(), String::new());
        let dependency_id = dependency.id.clone();
        let mut leased_source =
            crate::test_utils::fixture_issue("leased source".into(), String::new());
        let leased_source_id = leased_source.id.clone();
        leased_source.dependencies.push(dependency_id.clone());
        let mut unleased_source =
            crate::test_utils::fixture_issue("unleased source".into(), String::new());
        let unleased_source_id = unleased_source.id.clone();
        unleased_source.dependencies.push(dependency_id.clone());
        [dependency, leased_source, unleased_source]
            .into_iter()
            .for_each(|issue| seed_issue(&executor.storage, issue));
        plant_foreign_lease(&executor, &leased_source_id);

        let error = executor
            .graph()
            .remove_dependencies(&leased_source_id, std::slice::from_ref(&dependency_id))
            .unwrap_err();

        let refusal = error
            .downcast_ref::<crate::errors::ForeignLeaseError>()
            .expect("the strict refusal is a ForeignLeaseError");
        assert_eq!(refusal.leases()[0].issue_id, leased_source_id);
        let dependencies = executor
            .storage
            .load_issue(&leased_source_id)
            .unwrap()
            .dependencies;
        assert_eq!(
            dependencies.as_slice(),
            std::slice::from_ref(&dependency_id)
        );

        let result = executor
            .graph()
            .remove_dependencies(&unleased_source_id, std::slice::from_ref(&dependency_id))
            .unwrap();

        assert!(result.warnings.is_empty());
        assert_eq!(result.removed, [dependency_id]);
        assert!(executor
            .storage
            .load_issue(&unleased_source_id)
            .unwrap()
            .dependencies
            .is_empty());
    }

    #[test]
    fn test_dependency_batches_warn_for_the_leased_target() {
        use crate::commands::test_helpers::{
            plant_foreign_lease, seed_issue, setup_coordinated_with_enforcement,
        };

        let executor = setup_coordinated_with_enforcement("warn");
        let source = crate::test_utils::fixture_issue("source".into(), String::new());
        let source_id = source.id.clone();
        let dependency = crate::test_utils::fixture_issue("dependency".into(), String::new());
        let dependency_id = dependency.id.clone();
        [source, dependency]
            .into_iter()
            .for_each(|issue| seed_issue(&executor.storage, issue));
        let holder = plant_foreign_lease(&executor, &source_id);

        let added = add_reducing_edge(&executor, &source_id, &dependency_id).unwrap();
        let removed = executor
            .graph()
            .remove_dependencies(&source_id, std::slice::from_ref(&dependency_id))
            .unwrap();

        assert!(added
            .warnings
            .iter()
            .any(|warning| warning.contains(&holder.to_string())));
        assert!(removed
            .warnings
            .iter()
            .any(|warning| warning.contains(&holder.to_string())));
    }

    #[derive(Default)]
    struct OneFailure(std::sync::Mutex<Option<MutationPoint>>);

    impl crate::storage::MutationInterruptionInjector for OneFailure {
        fn check(&self, point: &MutationPoint) -> std::io::Result<()> {
            let mut selected = self.0.lock().unwrap();
            if selected.as_ref() == Some(point) {
                selected.take();
                return Err(std::io::Error::other("injected dependency removal failure"));
            }
            Ok(())
        }
    }

    #[test]
    fn test_dependency_add_rederives_and_preserves_concurrent_issue_change() {
        let storage = InMemoryStorage::new();
        storage.add_data_file("config.toml", "[worktree]\nenforce_leases = \"off\"\n");
        let dependency = crate::test_utils::fixture_issue("dependency".into(), String::new());
        let dependency_id = dependency.id.clone();
        crate::commands::test_helpers::seed_issue(&storage, dependency);
        let mut source = crate::test_utils::fixture_issue("source".into(), String::new());
        source.state = State::Ready;
        let source_id = source.id.clone();
        crate::commands::test_helpers::seed_issue(&storage, source.clone());
        source.title = "concurrent title".to_string();
        let storage = crate::commands::test_helpers::with_apply_race(
            storage,
            crate::commands::test_helpers::SessionRaceAction::Save(Box::new(source)),
        );
        let executor = crate::commands::test_helpers::memory_executor(storage);

        add_reducing_edge(&executor, &source_id, &dependency_id).unwrap();

        let updated = executor.storage.load_issue(&source_id).unwrap();
        assert_eq!(updated.title, "concurrent title");
        assert_eq!(updated.dependencies, vec![dependency_id]);
        assert_eq!(updated.state, State::Backlog);
        let events = executor.storage.read_events().unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(
            events
                .iter()
                .map(|event| event.get_type())
                .collect::<Vec<_>>(),
            [EventTag::IssueStateChanged, EventTag::IssueUpdated].map(EventTag::as_str)
        );
        let first = serde_json::to_value(&events[0]).unwrap();
        let second = serde_json::to_value(&events[1]).unwrap();
        assert_eq!(first["timestamp"], second["timestamp"]);
    }

    #[test]
    fn test_dependency_removal_and_auto_ready_recover_together() {
        let failures = std::sync::Arc::new(OneFailure(std::sync::Mutex::new(Some(
            MutationPoint::BeforeCommitCheck,
        ))));
        let storage = InMemoryStorage::with_mutation_interruptions(failures);
        storage.add_data_file("config.toml", "");
        let recovered = storage.without_mutation_interruptions();
        let layout = storage.repository_layout();

        let mut dependency = crate::test_utils::fixture_issue("dependency".into(), String::new());
        dependency.state = State::Done;
        let dependency_id = dependency.id.clone();
        crate::commands::test_helpers::seed_issue(&storage, dependency);
        let mut source = crate::test_utils::fixture_issue("source".into(), String::new());
        source.state = State::Backlog;
        source.dependencies = vec![dependency_id.clone()];
        let source_id = source.id.clone();
        crate::commands::test_helpers::seed_issue(&storage, source);

        let executor = CommandExecutor::new(storage)
            .with_layout(layout.clone())
            .unwrap();
        assert!(executor
            .graph()
            .remove_dependencies(&source_id, std::slice::from_ref(&dependency_id))
            .is_err());

        drop(recovered.open_mutation_session(layout.clone()).unwrap());
        let unchanged = recovered.load_issue(&source_id).unwrap();
        assert_eq!(unchanged.state, State::Backlog);
        assert_eq!(unchanged.dependencies, vec![dependency_id.clone()]);
        assert!(recovered.read_events().unwrap().is_empty());

        let executor = CommandExecutor::new(recovered.clone())
            .with_layout(layout)
            .unwrap();
        executor
            .graph()
            .remove_dependencies(&source_id, std::slice::from_ref(&dependency_id))
            .unwrap();
        let updated = recovered.load_issue(&source_id).unwrap();
        assert_eq!(updated.state, State::Ready);
        assert!(updated.dependencies.is_empty());
        let events = recovered.read_events().unwrap();
        assert!(events
            .iter()
            .any(|event| event.get_type() == "issue_updated"));
        assert!(events
            .iter()
            .any(|event| event.get_type() == "issue_state_changed"));
    }

    #[test]
    fn test_dependency_removal_graph_block_commits_edge_and_attempt_event() {
        let storage = InMemoryStorage::new();
        storage.add_data_file("config.toml", "");
        storage.add_data_file(
            "rules.toml",
            r#"
[[rules]]
name = "ready-needs-design"
when = { type = "epic", state = "ready" }
severity = "error"
enforce = true
assert = { dependency-shape = { target = { type = "design" }, mode = "must" } }
"#,
        );
        let layout = storage.repository_layout();

        let mut dependency = crate::test_utils::fixture_issue("dependency".into(), String::new());
        dependency.state = State::Done;
        let dependency_id = dependency.id.clone();
        crate::commands::test_helpers::seed_issue(&storage, dependency);
        let mut source = crate::test_utils::fixture_issue("source".into(), String::new());
        source.state = State::Backlog;
        source.labels = vec!["type:epic".into()];
        source.dependencies = vec![dependency_id.clone()];
        let source_id = source.id.clone();
        crate::commands::test_helpers::seed_issue(&storage, source);

        let executor = CommandExecutor::new(storage.clone())
            .with_layout(layout)
            .unwrap();
        let error = executor
            .graph()
            .remove_dependencies(&source_id, std::slice::from_ref(&dependency_id))
            .expect_err("the ready graph rule blocks only the automatic transition");
        assert!(error
            .downcast_ref::<crate::errors::TransitionBlockedError>()
            .is_some());

        let updated = storage.load_issue(&source_id).unwrap();
        assert_eq!(updated.state, State::Backlog);
        assert!(updated.dependencies.is_empty());
        let event_types = storage
            .read_events()
            .unwrap()
            .into_iter()
            .map(|event| event.get_type().to_string())
            .collect::<Vec<_>>();
        assert_eq!(
            event_types,
            [EventTag::IssueUpdated, EventTag::TransitionBlocked].map(EventTag::as_str)
        );
    }

    #[test]
    fn test_dependency_removal_repeated_id_is_not_found_after_its_removal() {
        let storage = InMemoryStorage::new();
        storage.add_data_file("config.toml", "");
        let layout = storage.repository_layout();
        let dependency = crate::test_utils::fixture_issue("dependency".into(), String::new());
        let dependency_id = dependency.id.clone();
        crate::commands::test_helpers::seed_issue(&storage, dependency);
        let mut source = crate::test_utils::fixture_issue("source".into(), String::new());
        source.dependencies = vec![dependency_id.clone()];
        let source_id = source.id.clone();
        crate::commands::test_helpers::seed_issue(&storage, source);

        let executor = CommandExecutor::new(storage).with_layout(layout).unwrap();
        let result = executor
            .graph()
            .remove_dependencies(&source_id, &[dependency_id.clone(), dependency_id.clone()])
            .unwrap();
        assert_eq!(result.removed, vec![dependency_id.clone()]);
        assert_eq!(result.not_found, vec![dependency_id]);
    }

    #[test]
    fn test_remove_dependency_uses_the_exact_target_when_issue_prefixes_collide() {
        let storage = InMemoryStorage::new();
        storage.add_data_file("config.toml", "[worktree]\nenforce_leases = \"off\"\n");
        let mut dependency = crate::test_utils::fixture_issue("dep".into(), String::new());
        dependency.id = crate::test_utils::issue_id(0x1111_1111_1111_1111_1111_1111_2222_1111);
        let mut source = crate::test_utils::fixture_issue("source".into(), String::new());
        source.id = crate::test_utils::issue_id(0x1111_1111_1111_1111_1111_1111_1111_1111);
        source.dependencies = vec![dependency.id.clone()];
        crate::commands::test_helpers::seed_issue(&storage, source.clone());
        crate::commands::test_helpers::seed_issue(&storage, dependency.clone());
        let mut collision = crate::test_utils::fixture_issue("collision".into(), String::new());
        collision.id = crate::test_utils::issue_id(0x2222_2222_2222_2222_2222_2222_2222_2222);
        crate::commands::test_helpers::seed_issue(&storage, collision);
        let executor = crate::commands::test_helpers::memory_executor(storage);

        executor
            .graph()
            .remove_dependency(&source.id, &dependency.id)
            .unwrap();
        assert!(executor
            .storage
            .load_issue(&source.id)
            .unwrap()
            .dependencies
            .is_empty());
    }

    #[test]
    fn test_remove_dependency_removes_a_target_whose_record_is_gone() {
        let storage = InMemoryStorage::new();
        storage.add_data_file("config.toml", "[worktree]\nenforce_leases = \"off\"\n");
        let mut dependency = crate::test_utils::fixture_issue("dep".into(), String::new());
        dependency.id = crate::test_utils::issue_id(0x1111_1111_1111_1111_1111_1111_2222_1111);
        let mut source = crate::test_utils::fixture_issue("source".into(), String::new());
        source.id = crate::test_utils::issue_id(0x1111_1111_1111_1111_1111_1111_1111_1111);
        source.dependencies = vec![dependency.id.clone()];
        crate::commands::test_helpers::seed_issue(&storage, source.clone());
        let executor = crate::commands::test_helpers::memory_executor(storage);

        executor
            .graph()
            .remove_dependency(&source.id, &dependency.id)
            .unwrap();
        assert!(executor
            .storage
            .load_issue(&source.id)
            .unwrap()
            .dependencies
            .is_empty());
    }
}
