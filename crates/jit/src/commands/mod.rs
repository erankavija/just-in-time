//! Command execution logic for all CLI operations.
//!
//! The `CommandExecutor` handles all business logic for issue management,
//! dependency manipulation, gate operations, and event logging.
//!
//! This module is organized into submodules by functional area:
//! - `bootstrap`: Repository opening for one CLI invocation
//! - `issue`: Issue CRUD operations and lifecycle management
//! - `dependency`: Dependency graph operations  
//! - `breakdown`: Bracket-aware breakdown operations
//! - `template`: Graph-template apply engine (`jit apply <template> <container>`):
//!   the plan-before-fan-out scaffold (planning node `P` + breakdown node `B`),
//!   validating, snapshotting anchors, and committing the expanded delta
//! - `template_expand`: pure expansion of a graph template into the delta the
//!   apply engine commits (issues to create, edges to add/remove, anchor gates)
//! - `config`: `jit config set` write (target-file resolution, typed value
//!   validation incl. `project.name`, atomic write) and `jit config get`'s
//!   generic dotted-path accessor over the whole configuration surface
//! - `gate`: Quality gate operations
//! - `graph`: Graph visualization and traversal
//! - `query`: Issue query operations
//! - `validate`: Validation and status operations
//! - `labels`: Label operations
//! - `document`: Document reference operations
//! - `events`: Event log operations
//! - `search`: Issue search operations
//! - `item`: Addressable-item queries (`jit item list/show/search`) over the pure
//!   item model

mod archive;
pub mod batch_create;
mod bootstrap;
pub mod bulk_update;
pub mod claim;
mod config;
mod dependency;
mod document;
#[cfg(test)]
mod event_tail_tests;
mod events;
mod gate;
mod gate_check;
mod gate_cli_tests;
pub mod graph;
pub mod hooks;
mod init;
pub mod invariant;
mod issue;
pub mod item;
mod labels;
mod profile;
pub mod project;
mod query;
#[cfg(test)]
mod read_session_tests;
mod search;
pub mod serve;
pub mod snapshot;
mod template;
pub mod template_expand;
mod validate;
pub mod worktree;

// Every item inside is called only from #[cfg(test)] code within this crate.
// When `jit` is compiled as a plain `test-support` dependency without
// `cfg(test)` (e.g. crates/server's own test build, which links this crate's
// MutationInterruptionInjector surface but never calls into this module), the
// module stays reachable but every item in it goes genuinely uncalled in that
// one configuration.
#[cfg(any(test, feature = "test-support"))]
#[allow(dead_code)]
pub mod test_helpers;

pub use archive::ArchiveOps;
pub use batch_create::{
    BatchCreateOutcome, BatchDryRunOutcome, BatchIssueDef, BatchValidationError,
    BatchValidationProblem,
};
pub use bootstrap::{open_repository, OpenedRepository, RepositoryInvocation};
pub use bulk_update::{BulkUpdateResult, UpdateOperations};
pub use claim::ClaimOps;
pub use config::{
    resolve_dotted_key, ConfigGetOutcome, ConfigKeyError, ConfigOps, ConfigSetOutcome,
    ConfigValidationReport,
};
pub use document::DocumentDirectoryResponse;
pub use document::DocumentOps;
pub use gate::{
    FieldEdit, GateNotRequiredError, GateOps, GatePassAllEntry, GatePassFailed, GatePassOutcome,
    GateStatusArgumentsTransposedError, GateUpdate, ManualGateAttestationRequiredError,
    PassAllOutcome,
};
pub use gate_check::{LatestGateRuns, NamedGateRun, VerdictSource};
pub use graph::{BatchExport, BoundaryEdge, GraphExportFormat, GraphOps};
pub use graph::{
    DependencySummary, DependencyTreeNode, DependencyTreeScope, DivergenceResponse, DivergenceView,
    GraphDepsNodesKey, GraphDepsTreeResponse, GraphExportOutput, GraphExportText,
    GraphExportWritten, GraphRootsResponse, GraphTreeNodesKey, GraphTreeResponse,
    HierarchyNodeView, MembershipDivergencesKey, RootsKey, TreeRoot,
};
pub use init::FreshInitResult;
pub use invariant::InvariantCheckResult;
pub use issue::{
    ChildrenKey, ChildrenScope, ContainerHeader, ContainerProgressResponse, GateStatusEntry,
    GateView, IssueChildrenResponse, IssueShowResponse, IssueStatusResponse, UnmetDependency,
};
pub use issue::{
    DescriptionUpdate, IssueCreation, IssueDeletion, IssueLocalUpdate, IssueMutation, IssueOps,
};
pub use item::{ItemListResult, ItemOps, ItemShowResult};
pub use profile::{
    parse_profile_selector, parse_profile_selectors, parse_profile_variable_assignments,
    ProfileApplyError, ProfileNotFoundError, ProfileOps, ProfileResolutionError, ProfileSelection,
    ProfileSelectorError, ProfileVariableOptions, SelectedProfile, UNCOMMITTED_TARGETS_RESOLUTION,
};
pub use project::{ProjectRenderResult, ProjectionRenderReport};
pub use query::QueryOps;
pub use query::{ByStateKey, RollupTotals, StateCount, StateRollup};
pub use search::{ContentMatch, SemanticIssueMatch, SemanticSearchOptions};
pub use template::{TemplateApplyResult, TemplateOps, UpstreamMove, UpstreamMoveReport};
pub use template_expand::{
    expand_template, validate_delta_acyclic, AnchorGates, DeltaEdge, DeltaEndpoint, PlannedNode,
    PlannedUpstreamMove, TemplateDelta,
};
pub use validate::ValidationOps;

// Re-export WorktreeIdentity for init return type
pub use crate::storage::worktree_identity::WorktreeIdentity;

// Common imports used across modules
use crate::config::JitConfig;
use crate::declarations::{GateDefinition, GateMode};
use crate::domain::identity::{GateKey, IssueId};
use crate::domain::list_envelope::{CollectionKey, ListEnvelope};
use crate::domain::queries::ReadinessScope;
use crate::domain::{
    is_dependency_met, Event, EventBody, GateEvaluationStability, GateState, GateStatus, Issue,
    Priority, ReadinessCorrection, State,
};
use crate::graph::DependencyGraph;
use crate::labels as label_utils;
use crate::storage::IssueStore;
// Type hierarchy validation (currently only validates type labels)
use anyhow::{anyhow, Context, Result};
use schemars::JsonSchema;
use serde::Serialize;
use std::cell::RefCell;
use std::sync::OnceLock;

thread_local! {
    /// The one production-context factory for the current dispatch thread.
    ///
    /// CLI dispatch is synchronous, while the thread-local boundary prevents parallel
    /// in-process invocations from sharing annotations. Scoped replacement below restores
    /// the previous value for nested calls and during unwinding.
    static PRODUCTION_MUTATION_CONTEXT_FACTORY: RefCell<crate::repository_state::MutationContextFactory> =
        RefCell::new(crate::repository_state::MutationContextFactory::default());
}

/// Construct the operation-scoped production mutation context.
///
/// Every command and integration helper uses this factory boundary. The context receives
/// whichever annotation dispatch installed, and an invocation whose dispatch found no fact
/// worth annotating builds an unannotated context.
pub fn production_mutation_context() -> crate::repository_state::MutationContext {
    PRODUCTION_MUTATION_CONTEXT_FACTORY.with(|factory| factory.borrow().create())
}

/// Bounds for the captures that mutate one named issue: a claim, a captured
/// issue mutation, and a document reference edit.
///
/// Each declares every path it reads — one issue record, the event log's end, and for
/// a gate transition the gate registry — and requests no listing, so no path can
/// enter the capture that the caller did not name. Shape is what bounds it, and
/// the depth is the deepest of those constructions: an issue record one name
/// below the `issues` directory. A caller reaching deeper overrides `max_depth`
/// alone, since that is the only dimension its shape decides.
///
/// `max_bytes` is unbounded: issue records and the log's final line have no
/// declared size limit. The capture never reads earlier log lines.
fn issue_mutation_capture_budget() -> crate::repository_state::CaptureBudget {
    use crate::repository_state::{CaptureBudget, VirtualPath};

    CaptureBudget {
        max_listings: 0,
        max_bytes: u64::MAX,
        max_depth: VirtualPath::ISSUES.relative().depth().saturating_add(1),
    }
}

/// The `gate-runs` directory, `issue`'s directory in it, and the paths the
/// gate-run records `context` derives ids for at `runs` are published at: what
/// a mutation publishing those records of `issue` must capture.
///
/// Gate-run records take the first identifiers a mutation derives, so a
/// mutation that also creates issues cannot use this.
fn gate_run_record_paths(
    context: &crate::repository_state::MutationContext,
    issue: &IssueId,
    runs: std::ops::Range<u64>,
) -> Vec<crate::repository_state::VirtualPath> {
    use crate::repository_state::VirtualPath;

    [
        VirtualPath::GATE_RUNS,
        VirtualPath::gate_run_issue_directory(issue),
    ]
    .into_iter()
    .chain(runs.map(|index| VirtualPath::gate_run_record(issue, &context.gate_run_id_at(index))))
    .collect()
}

/// The verdict record a mutation recording `run` publishes, with the
/// directories above it that decide its creates: what that mutation must
/// capture. Empty when `run` holds no reusable verdict.
fn gate_verdict_record_paths(
    run: &crate::domain::GateRunResult,
) -> Result<Vec<crate::repository_state::VirtualPath>> {
    run.reusable_digest()
        .map(|digest| {
            let record =
                crate::repository_state::VirtualPath::gate_verdict_record(&run.gate_key, digest);
            let mut paths = record.ancestor_directories()?;
            paths.push(record);
            Ok(paths)
        })
        .transpose()
        .map(Option::unwrap_or_default)
}

/// An annotation installed for as long as this guard lives.
///
/// This is the mechanism behind the dispatch-scoped annotation: dropping the guard
/// restores the previously installed annotation, whether the scope ended by returning
/// or by unwinding, so nested and repeated in-process invocations cannot leak facts
/// into one another. Top-level CLI dispatch holds the guard, because its command match
/// spans the remainder of the dispatch scope rather than a closure;
/// [`with_dispatch_mutation_annotation`] is the closure form over this same guard.
#[must_use = "the annotation is uninstalled as soon as the guard is dropped"]
pub struct DispatchMutationAnnotation(Option<crate::repository_state::MutationContextAnnotation>);

impl DispatchMutationAnnotation {
    /// Install `annotation` for every production mutation context built until the
    /// returned guard is dropped.
    pub fn install(annotation: crate::repository_state::MutationContextAnnotation) -> Self {
        Self(
            PRODUCTION_MUTATION_CONTEXT_FACTORY
                .with(|factory| factory.borrow_mut().replace_annotation(Some(annotation))),
        )
    }
}

impl Drop for DispatchMutationAnnotation {
    fn drop(&mut self) {
        PRODUCTION_MUTATION_CONTEXT_FACTORY.with(|factory| {
            factory.borrow_mut().replace_annotation(self.0.take());
        });
    }
}

/// Run one dispatch with an annotation stamped into every production mutation context it
/// constructs.
///
/// The prior annotation is restored when `dispatch` returns or unwinds, so nested and
/// repeated in-process invocations cannot leak facts into one another.
pub fn with_dispatch_mutation_annotation<T>(
    annotation: crate::repository_state::MutationContextAnnotation,
    dispatch: impl FnOnce() -> T,
) -> T {
    let _scope = DispatchMutationAnnotation::install(annotation);
    dispatch()
}

// ── Mutation-session retry contract (mutation-session-contract) ──────────────
//
// One owner of the command-layer capture/plan/apply/retry protocol: the retry
// bound, the apply-conflict classification, and the terminal "did not converge"
// error each live here exactly once. Every command site drives its retry
// through these combinators rather than a hand-copied
// `for _ in 0..MUTATION_SESSION_RETRY_LIMIT` loop or a per-site
// `RetryableConflict => continue` arm.
//
// Two entry points share the same bound and terminal error:
//
// * [`with_mutation_attempts`] — the retry driver. It holds NO session, so a
//   caller may open and release a preflight session, take a claims guard, and
//   run an external subprocess between attempts without inverting lock ordering.
// * [`with_mutation_session`] — the session-passed convenience for pure
//   single-session sites: it opens one fresh mutation session per attempt and
//   applies the plan the closure returns through [`classify_apply`].

/// Maximum capture/apply attempts before a mutation session is reported
/// non-convergent.
///
/// The single home of the retry bound that command retry loops previously
/// copied as the literal `8`.
const MUTATION_SESSION_RETRY_LIMIT: usize = 8;

/// Byte ceiling on the repository image one command captures.
pub(super) const CAPTURE_MAX_BYTES: u64 = 512 * 1024 * 1024;

/// Terminal error for a mutation session that keeps losing its capture/apply
/// race.
///
/// Replaces the bespoke "did not converge after repeated conflicts" bails: it
/// names the operation and the number of attempts made, and maps to the generic
/// exit code through a single arm in `output::failure::classify`.
#[derive(Debug, thiserror::Error)]
#[error("{operation} did not converge after {attempts} capture conflicts")]
pub struct MutationSessionExhausted {
    operation: &'static str,
    attempts: usize,
}

/// Outcome of one retry attempt: a converged value, or a signal to retry.
pub enum AttemptOutcome<T> {
    /// The attempt converged with this value; stop retrying.
    Done(T),
    /// The attempt lost a capture/apply race; retry against a fresh capture.
    Retry,
}

/// Fold one `apply` result into an [`AttemptOutcome`] — the single place a
/// [`RepositoryStateStoreError::RetryableConflict`] raised on apply is
/// interpreted.
///
/// A retryable conflict becomes [`AttemptOutcome::Retry`]; any other storage
/// error propagates; a successful apply carries `value` as
/// [`AttemptOutcome::Done`].
///
/// [`RepositoryStateStoreError::RetryableConflict`]: crate::storage::RepositoryStateStoreError::RetryableConflict
pub fn classify_apply<T>(
    outcome: std::result::Result<impl Sized, crate::storage::RepositoryStateStoreError>,
    value: T,
) -> Result<AttemptOutcome<T>> {
    match outcome {
        Ok(_) => Ok(AttemptOutcome::Done(value)),
        Err(crate::storage::RepositoryStateStoreError::RetryableConflict { .. }) => {
            Ok(AttemptOutcome::Retry)
        }
        Err(error) => Err(error.into()),
    }
}

/// Fold one `capture` result into a retry signal for sites that classify
/// capture conflicts inline.
///
/// A retryable conflict on capture becomes `Ok(None)` (retry); any other
/// storage error propagates; a successful capture yields `Ok(Some(image))`.
/// This mirrors the fold the `capture_*` helpers already apply, so an inline
/// capture site can share the same interpretation instead of writing its own
/// `RetryableConflict => continue` arm.
pub fn capture_or_retry(
    outcome: std::result::Result<
        crate::repository_state::RepositoryImage,
        crate::storage::RepositoryStateStoreError,
    >,
) -> Result<Option<crate::repository_state::RepositoryImage>> {
    match outcome {
        Ok(image) => Ok(Some(image)),
        Err(crate::storage::RepositoryStateStoreError::RetryableConflict { .. }) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Capture `spec` and, in the same round, every request `discover` adds from
/// the image read so far, until it adds none.
///
/// Each request is read once: the session grows the image rather than
/// recapturing it, so no read is compared with an earlier one. `Ok(None)` is a
/// retryable conflict.
pub(crate) fn capture_discovering(
    session: &mut (dyn crate::storage::RepositoryReadSession + '_),
    spec: crate::repository_state::CaptureSpec,
    discover: impl FnMut(
        &crate::repository_state::RepositoryImage,
        &mut crate::repository_state::CaptureSpec,
    ) -> Result<()>,
) -> Result<Option<crate::repository_state::RepositoryImage>> {
    match capture_or_retry(session.capture(spec))? {
        Some(image) => grow_discovering(session, image, discover),
        None => Ok(None),
    }
}

/// [`capture_discovering`] continued from an `image` the round has read.
pub(crate) fn grow_discovering(
    session: &mut (dyn crate::storage::RepositoryReadSession + '_),
    image: crate::repository_state::RepositoryImage,
    mut discover: impl FnMut(
        &crate::repository_state::RepositoryImage,
        &mut crate::repository_state::CaptureSpec,
    ) -> Result<()>,
) -> Result<Option<crate::repository_state::RepositoryImage>> {
    let mut image = Some(image);
    while let Some(read) = image {
        let mut spec = read.capture_spec().clone();
        discover(&read, &mut spec)?;
        if &spec == read.capture_spec() {
            return Ok(Some(read));
        }
        image = capture_or_retry(session.extend(read, spec))?;
    }
    Ok(None)
}

/// The configuration of the images one discovery grows, from the declaration
/// memo the images share, kept for the consumer of the returned image.
///
/// Every round with the sources of an earlier one reuses that round's parse,
/// its failure included.
pub(crate) struct ConfigurationParse<F = ConfigurationOf> {
    configuration_of: F,
    /// The last round's parse, which the returned configuration borrows.
    kept: Option<std::sync::Arc<crate::declarations::ParsedConfiguration>>,
    default: crate::config::JitConfig,
    default_schemas: std::sync::OnceLock<crate::declarations::DefaultSchemas>,
}

/// The parse of a captured image's configuration sources.
pub(crate) type ConfigurationOf = fn(
    &crate::repository_state::RepositoryImage,
) -> std::result::Result<
    std::sync::Arc<crate::declarations::ParsedConfiguration>,
    crate::repository_state::ProducerError,
>;

impl ConfigurationParse {
    /// Parse the sources [`crate::repository_state::configuration_of`] reads.
    pub(crate) fn captured() -> Self {
        Self::new(crate::repository_state::configuration_of)
    }
}

impl<F> ConfigurationParse<F>
where
    F: Fn(
        &crate::repository_state::RepositoryImage,
    ) -> std::result::Result<
        std::sync::Arc<crate::declarations::ParsedConfiguration>,
        crate::repository_state::ProducerError,
    >,
{
    /// Parse the sources `configuration_of` reads.
    pub(crate) fn new(configuration_of: F) -> Self {
        Self {
            configuration_of,
            kept: None,
            default: crate::config::JitConfig::default(),
            default_schemas: std::sync::OnceLock::new(),
        }
    }

    /// The configuration of `image`, or its failure for a discovery that
    /// stops on it.
    pub(crate) fn parse(
        &mut self,
        image: &crate::repository_state::RepositoryImage,
    ) -> std::result::Result<&crate::config::JitConfig, crate::repository_state::ProducerError>
    {
        let parsed = self.kept.insert((self.configuration_of)(image)?);
        parsed.assembled().map_err(|error| error.clone().into())
    }

    /// The configuration of `image` and the schema files its default rules
    /// derive, or the default configuration's for a discovery that plans past
    /// a failure, which [`Self::into_config`] reports.
    pub(crate) fn parse_or_default(
        &mut self,
        image: &crate::repository_state::RepositoryImage,
    ) -> (
        &crate::config::JitConfig,
        &crate::declarations::DefaultSchemas,
    ) {
        let default = || {
            (
                &self.default,
                self.default_schemas
                    .get_or_init(|| crate::repository_state::default_schema_paths(&self.default)),
            )
        };
        match (self.configuration_of)(image) {
            Ok(parsed) => {
                let parsed = self.kept.insert(parsed);
                match (parsed.assembled(), parsed.default_schemas()) {
                    (Ok(config), Some(schemas)) => (config, schemas),
                    _ => default(),
                }
            }
            Err(_) => default(),
        }
    }

    /// The configuration of `image`, the image the discovery returned, by value.
    pub(crate) fn into_config(
        self,
        image: &crate::repository_state::RepositoryImage,
    ) -> std::result::Result<crate::config::JitConfig, crate::repository_state::ProducerError> {
        Ok((self.configuration_of)(image)?.assemble()?)
    }
}

/// Report an occupied repository export target as the caller-facing
/// already-exists failure naming the output path the invocation asked for.
///
/// The typed export error names the canonical repository path it refused; an
/// adopter asked for the path they typed. Every command publishing a file at a
/// caller-chosen output path reports that refusal in the same words, so the
/// translation lives here rather than once per command
/// (`@/inv/convention-convergence`).
pub(crate) fn map_occupied_export_error(
    result: Result<()>,
    output: &std::path::Path,
) -> Result<()> {
    match result {
        Err(error)
            if matches!(
                error.downcast_ref::<crate::repository_state::RepositoryExportError>(),
                Some(crate::repository_state::RepositoryExportError::OccupiedTarget(_))
            ) =>
        {
            Err(crate::errors::AlreadyExistsError::new(format!(
                "Output path already exists: {}",
                output.display()
            ))
            .into())
        }
        other => other,
    }
}

/// Drive `attempt` up to `MUTATION_SESSION_RETRY_LIMIT` times, owning the
/// retry bound and the terminal [`MutationSessionExhausted`] error.
///
/// Each call returns [`AttemptOutcome::Done`] to stop with a value,
/// [`AttemptOutcome::Retry`] to try again, or an error to abort immediately.
/// The driver holds no session, so the closure may open and release sessions,
/// take a claims guard, and run subprocesses between attempts. When the bound is
/// exhausted `operation` is reported as non-convergent via
/// [`MutationSessionExhausted`].
pub fn with_mutation_attempts<T>(
    operation: &'static str,
    mut attempt: impl FnMut() -> Result<AttemptOutcome<T>>,
) -> Result<T> {
    for _ in 0..MUTATION_SESSION_RETRY_LIMIT {
        match attempt()? {
            AttemptOutcome::Done(value) => return Ok(value),
            AttemptOutcome::Retry => continue,
        }
    }
    Err(MutationSessionExhausted {
        operation,
        attempts: MUTATION_SESSION_RETRY_LIMIT,
    }
    .into())
}

/// One step of a session-passed mutation attempt driven by
/// [`with_mutation_session`].
///
/// The plan carried by `Apply` is the dominant field, but this enum is a
/// transient control value returned once per attempt and immediately consumed by
/// the driver — never stored in a collection — so the inline
/// [`MaterializationPlan`](crate::repository_state::MaterializationPlan) is
/// carried by value rather than boxed onto the retry hot path.
#[allow(clippy::large_enum_variant)]
pub enum SessionStep<T> {
    /// Apply this plan through [`classify_apply`]; on success the attempt
    /// converges with the carried value.
    Apply(crate::repository_state::MaterializationPlan, T),
    /// The attempt converged without applying a plan (e.g. a read-only path).
    Done(T),
    /// The captured base is stale; open a fresh session and retry.
    Retry,
}

/// Retry driver for the pure single-session sites: open one fresh mutation
/// session per attempt, hand it to `attempt`, and apply the returned plan
/// through [`classify_apply`].
///
/// Built on [`with_mutation_attempts`], so the retry bound and terminal error
/// stay shared with the self-managed sites. The store generic keeps this a free
/// function usable from both methods and the free-function command entry points.
pub fn with_mutation_session<S: crate::storage::RepositoryStateStore, T>(
    store: &S,
    layout: &crate::repository_state::RepositoryLayout,
    operation: &'static str,
    mut attempt: impl FnMut(
        &mut dyn crate::storage::RepositoryMutationSession,
    ) -> Result<SessionStep<T>>,
) -> Result<T> {
    with_mutation_attempts(operation, || {
        let mut session = store.open_mutation_session(layout.clone())?;
        match attempt(session.as_mut())? {
            SessionStep::Done(value) => Ok(AttemptOutcome::Done(value)),
            SessionStep::Retry => Ok(AttemptOutcome::Retry),
            SessionStep::Apply(plan, value) => classify_apply(session.apply(&plan), value),
        }
    })
}

/// Capture `intent`'s target and finalize its export plan; `None` is a
/// retryable conflict.
fn derive_repository_export(
    session: &mut (dyn crate::storage::RepositoryReadSession + '_),
    intent: &crate::repository_state::RepositoryExportIntent,
    budget: crate::repository_state::CaptureBudget,
    context: &crate::repository_state::MutationContext,
) -> Result<Option<crate::repository_state::MaterializationPlan>> {
    capture_or_retry(session.capture(intent.capture_spec(budget)?))?
        .map(|image| {
            crate::repository_state::finalize_repository_export(&image, context, intent)
                .map_err(Into::into)
        })
        .transpose()
}

/// Budget of [`CommandExecutor::captured_declarations`]: named files only.
const DECLARATION_CAPTURE_BUDGET: crate::repository_state::CaptureBudget =
    crate::repository_state::CaptureBudget {
        max_listings: 0,
        max_bytes: CAPTURE_MAX_BYTES,
        max_depth: 32,
    };

/// The schema files the captured `rules.toml` names, or the decode or
/// derivation failure the declaration parse reports. The failure is the
/// memoized outcome of `image`'s rules bytes, so a discovery that plans past it
/// leaves the declaration parse to read it, not to decode again.
fn rule_schema_paths(
    image: &crate::repository_state::RepositoryImage,
) -> std::result::Result<
    Vec<crate::repository_state::VirtualPath>,
    crate::repository_state::DeclarationParseError,
> {
    use crate::repository_state::{DeclarationParseError, VirtualPath};

    let Some(bytes) = image.file_bytes(&VirtualPath::RULES)? else {
        return Ok(Vec::new());
    };
    image
        .declaration_memo()
        .rules(bytes)
        .schema_requests()?
        .iter()
        .map(|request| {
            VirtualPath::schema_reference(&request.reference).map_err(DeclarationParseError::from)
        })
        .collect()
}

#[cfg(test)]
use crate::storage::repository_state_store::READ_OPTIMISTIC_ATTEMPTS;

/// Read an admitted snapshot without taking a repository write lock (@/charter/D-25).
pub fn with_read_session<S: crate::storage::RepositoryStateStore, T>(
    store: &S,
    layout: &crate::repository_state::RepositoryLayout,
    operation: &'static str,
    mut read: impl FnMut(&mut dyn crate::storage::RepositoryReadSession) -> Result<Option<T>>,
) -> Result<T> {
    crate::storage::repository_state_store::retry_optimistic_reads(operation, || {
        read_optimistically(store, layout, &mut read)
    })
}

/// One optimistic attempt: `read`'s outcome when the store admits it.
fn read_optimistically<S: crate::storage::RepositoryStateStore, T>(
    store: &S,
    layout: &crate::repository_state::RepositoryLayout,
    read: &mut impl FnMut(&mut dyn crate::storage::RepositoryReadSession) -> Result<Option<T>>,
) -> Result<Option<Result<T>>> {
    let mut session = match store.open_read_session(layout.clone()) {
        Ok(session) => session,
        Err(crate::storage::RepositoryStateStoreError::RetryableConflict { .. }) => {
            return Ok(None)
        }
        Err(error) => return Err(error.into()),
    };
    let outcome = read(session.as_mut());
    Ok(
        match crate::storage::repository_state_store::admit_read_sources([session.admit()])? {
            Some(()) => match outcome {
                Err(error)
                    if matches!(
                        error.downcast_ref::<crate::storage::RepositoryStateStoreError>(),
                        Some(crate::storage::RepositoryStateStoreError::RetryableConflict { .. })
                    ) =>
                {
                    None
                }
                outcome => outcome.transpose(),
            },
            None => None,
        },
    )
}

/// Closed issue-local operations whose final record is derived from the issue
/// captured by the mutation session: a field update's gate and assignee steps,
/// gate preset application, and manual gate status.
#[derive(Clone)]
enum CapturedIssueMutation {
    Assign {
        assignee: crate::domain::Assignee,
    },
    Unassign,
    AddGates {
        gate_keys: Vec<GateKey>,
    },
    RemoveGates {
        gate_keys: Vec<GateKey>,
    },
    SetManualGateStatus {
        gate_key: GateKey,
        status: GateStatus,
        by: Option<crate::domain::Assignee>,
    },
}

#[derive(Debug)]
enum CapturedIssueMutationOutcome {
    Changed,
    Unchanged,
    GatesAdded {
        added: Vec<GateKey>,
        already_exist: Vec<GateKey>,
    },
    GatesRemoved {
        removed: Vec<GateKey>,
        not_found: Vec<GateKey>,
    },
}

struct DerivedCapturedIssueMutation {
    outcome: CapturedIssueMutationOutcome,
    intents: Vec<crate::repository_state::MutationIntent>,
}

/// Pure result of deriving one lifecycle transition from a closed repository
/// image. Graph-rule refusals carry their audit append so the coordinator can
/// commit the attempted transition before returning the typed error.
enum DerivedStateTransition {
    Applied {
        issue: Box<Issue>,
        warnings: Vec<String>,
        events: PhasedEvents,
        changed: bool,
    },
    GraphBlocked {
        error: crate::errors::TransitionBlockedError,
        events: PhasedEvents,
    },
}

/// Declarations and plan content captured from one mutation image, over which
/// the mutation evaluates graph rules at its timestamp.
struct CapturedGraphEvidence<'a> {
    declarations: &'a crate::repository_state::CapturedRepositoryDeclarations,
    plan_content: std::collections::HashMap<IssueId, String>,
    context: &'a crate::repository_state::MutationContext,
}

impl<'a> CapturedGraphEvidence<'a> {
    fn capture(
        declarations: &'a crate::repository_state::CapturedRepositoryDeclarations,
        image: &crate::repository_state::RepositoryImage,
        issues: &[Issue],
        context: &'a crate::repository_state::MutationContext,
    ) -> Result<Self> {
        Ok(Self {
            declarations,
            plan_content: validate::plan_content_with_issues(image, declarations.config(), issues)?,
            context,
        })
    }

    fn evaluate_graph(
        &self,
        rules: &[&crate::declarations::rules::Rule],
        firing_issues: &[Issue],
        issues: crate::domain::queries::IssueView<'_>,
    ) -> Result<Vec<crate::validation::graph::GraphFinding>> {
        let config = self.declarations.config();
        let namespaces = crate::config_manager::namespaces_from_config(config);
        let hierarchy =
            crate::domain::type_taxonomy::HierarchyConfig::from_declarations(&namespaces)?;
        Ok(crate::validation::graph::evaluate_graph_with_context(
            rules,
            firing_issues,
            &crate::validation::graph::GraphEvaluationContext {
                issues,
                hierarchy: &hierarchy,
                repo_default_format: config.content_format(),
                now: self.context.timestamp(),
                plan_content: &self.plan_content,
            },
        ))
    }
}

struct CapturedTransitionEvidence<'a> {
    issues: crate::domain::queries::IssueView<'a>,
    graph: &'a CapturedGraphEvidence<'a>,
}

/// One precheck execution retained across publication retries. A transition
/// reuses it whenever the bound target is unchanged, even when its captured
/// inputs moved; that drift is recorded on the reused run instead of launching
/// the checker again.
struct CachedPrecheckExecution {
    target_id: IssueId,
    /// The captured inputs are retained so a reused precheck can be recorded as
    /// stable or as having moved while its checker ran.
    evidence: gate_check::GateEvidence,
    execution: gate_check::PrecheckExecution,
}

fn checker_consumes_run_history(checker: &crate::declarations::GateChecker) -> bool {
    matches!(
        checker,
        crate::declarations::GateChecker::Exec {
            pass_context: true,
            ..
        }
    )
}

/// Whether `gate` is an automatic built-in checker that judges the whole
/// captured repository rather than one issue's slice of it.
pub(crate) fn is_broad_builtin_gate(gate: &crate::declarations::GateDefinition) -> bool {
    use crate::declarations::GateChecker;
    gate.mode == GateMode::Auto
        && !matches!(
            gate.checker,
            Some(GateChecker::Exec { .. } | GateChecker::ReviewPlaceholder)
        )
}

/// Whether `issue` requires a gate `registry` runs as a precheck.
fn has_precheck_gates(issue: &Issue, registry: &crate::declarations::GateRegistry) -> bool {
    !precheck_gates(issue, registry).is_empty()
}

/// Whether one of `issue`'s precheck gates validates the whole repository.
fn has_broad_precheck(issue: &Issue, registry: &crate::declarations::GateRegistry) -> bool {
    precheck_gates(issue, registry)
        .into_iter()
        .any(is_broad_builtin_gate)
}

/// The prompt file each of `issue`'s automatic precheck gates passes its checker.
fn precheck_prompt_paths(
    layout: &crate::repository_state::RepositoryLayout,
    issue: &Issue,
    registry: &crate::declarations::GateRegistry,
) -> Result<Vec<(GateKey, crate::repository_state::VirtualPath)>> {
    use crate::declarations::{GateChecker, GateStage};

    issue
        .gates_required
        .iter()
        .filter_map(|key| registry.gates.get(key).map(|gate| (key, gate)))
        .filter(|(_, gate)| gate.stage == GateStage::Precheck && gate.mode == GateMode::Auto)
        .filter_map(|(key, gate)| match &gate.checker {
            Some(GateChecker::Exec {
                pass_context: true,
                prompt_file: Some(path),
                ..
            }) => Some((key, path)),
            _ => None,
        })
        .map(|(key, path)| Ok((key.clone(), layout.classify_repository_relative(path)?)))
        .collect()
}

/// The precheck-stage gates `issue` requires that `registry` declares; a
/// filter over the resolved registry, resolving nothing.
fn precheck_gates<'a>(
    issue: &Issue,
    registry: &'a crate::declarations::GateRegistry,
) -> Vec<&'a crate::declarations::GateDefinition> {
    issue
        .gates_required
        .iter()
        .filter_map(|key| registry.gates.get(key))
        .filter(|gate| gate.stage == crate::declarations::GateStage::Precheck)
        .collect()
}

/// The evidence `issue`'s precheck gates read from `image`.
fn captured_precheck_evidence(
    image: &crate::repository_state::RepositoryImage,
    issue: &Issue,
    config: &crate::config::JitConfig,
    registry: &crate::declarations::GateRegistry,
    documents: Option<Vec<crate::domain::issue_documents::ListedDocument>>,
) -> Result<gate_check::CapturedGateEvidence> {
    gate_check::captured_gate_evidence(
        image,
        issue,
        config,
        &precheck_gates(issue, registry),
        documents,
    )
}

fn claims_mutation_guard(
    paths: &crate::storage::WorktreePaths,
) -> Result<Option<crate::storage::claim_coordinator::ClaimsMutationGuard>> {
    use crate::storage::{ClaimCoordinator, FileLocker};

    if !paths.has_claims_coordination() {
        return Ok(None);
    }
    let agent = crate::agent_config::resolve_agent_id(None)
        .unwrap_or(crate::domain::Assignee::SYSTEM_LEASE_CHECK);
    let worktree_id = match crate::storage::worktree_identity::read_worktree_id(paths)? {
        Some(id) => id,
        None => {
            crate::domain::identity::WorktreeId::try_from(paths.worktree_root.display().to_string())
                .with_context(|| {
                    format!(
                        "Invalid worktree id fallback from root path '{}'",
                        paths.worktree_root.display()
                    )
                })?
        }
    };
    let coordinator = ClaimCoordinator::new(
        paths.clone(),
        FileLocker::with_configured_timeout(),
        worktree_id,
        agent,
    );
    coordinator
        .lock()
        .map(crate::storage::claim_coordinator::ClaimsMutationGuard::hold)
        .map(Some)
}

/// Enforce leases for user-requested writes to existing issue targets:
/// `strict` refuses with a [`ForeignLeaseError`](crate::errors::ForeignLeaseError),
/// `warn` returns findings, and `off` returns none.
fn refuse_foreign_leases(
    mode: crate::config::EnforcementMode,
    targets: &[IssueId],
    conflicting_holder: impl Fn(&IssueId) -> Result<Option<crate::domain::Assignee>>,
) -> Result<Vec<(IssueId, String)>> {
    use crate::config::EnforcementMode;

    if mode == EnforcementMode::Off {
        return Ok(Vec::new());
    }
    let leases = targets
        .iter()
        .filter_map(|id| {
            conflicting_holder(id)
                .map(|holder| {
                    holder.map(|holder| crate::errors::ForeignLease {
                        issue_id: id.clone(),
                        holder,
                    })
                })
                .transpose()
        })
        .collect::<Result<Vec<_>>>()?;
    if mode == EnforcementMode::Strict && !leases.is_empty() {
        return Err(crate::errors::ForeignLeaseError::new(leases).into());
    }
    Ok(leases
        .into_iter()
        .map(|lease| {
            let finding = lease.to_string();
            (lease.issue_id, finding)
        })
        .collect())
}

/// [`refuse_foreign_leases`] over the leases a held claims guard read.
fn refuse_foreign_leases_held(
    mode: crate::config::EnforcementMode,
    targets: &[IssueId],
    guard: Option<&crate::storage::claim_coordinator::ClaimsMutationGuard>,
) -> Result<Vec<String>> {
    let agent = crate::agent_config::resolve_agent_id(None).ok();
    let findings = refuse_foreign_leases(mode, targets, |id| {
        Ok(guard
            .map(|guard| guard.conflicting_lease(id, agent.as_ref()))
            .transpose()?
            .flatten()
            .map(|lease| lease.agent_id))
    })?;
    Ok(findings.into_iter().map(|(_, finding)| finding).collect())
}

/// Refuse claiming `target` for `assignee` when anyone else leases it, whatever
/// the enforcement mode.
fn ensure_claim_available(
    guard: Option<&crate::storage::claim_coordinator::ClaimsMutationGuard>,
    target: &IssueId,
    assignee: &crate::domain::Assignee,
) -> Result<()> {
    refuse_foreign_leases(
        crate::config::EnforcementMode::Strict,
        std::slice::from_ref(target),
        |id| {
            Ok(guard
                .map(|guard| guard.conflicting_lease(id, Some(assignee)))
                .transpose()?
                .flatten()
                .map(|lease| lease.agent_id))
        },
    )
    .map(drop)
}

#[derive(Clone)]
enum CapturedLifecycleMutation {
    Claim {
        issue_id: IssueId,
        assignee: crate::domain::Assignee,
    },
    Release {
        issue_id: IssueId,
        reason: String,
        released_by: crate::domain::Assignee,
    },
    AutoDone {
        issue_id: IssueId,
    },
}

impl CapturedLifecycleMutation {
    fn issue_id(&self) -> &IssueId {
        match self {
            Self::Claim { issue_id, .. }
            | Self::Release { issue_id, .. }
            | Self::AutoDone { issue_id } => issue_id,
        }
    }

    /// The state this transition requests for `issue`.
    fn requested_state(&self, issue: &Issue) -> State {
        match (self, issue.state) {
            (Self::Claim { .. }, State::Ready) => State::InProgress,
            (Self::Release { .. }, State::InProgress) => State::Ready,
            (Self::AutoDone { .. }, _) if issue.should_auto_transition_to_done() => State::Done,
            (_, state) => state,
        }
    }
}

fn lifecycle_requires_prechecks(request: &CapturedLifecycleMutation, issue: &Issue) -> bool {
    state_change_requires_prechecks(issue, request.requested_state(issue))
}

/// Whether moving `issue` to `target` first runs its precheck gates.
fn state_change_requires_prechecks(issue: &Issue, target: State) -> bool {
    issue.state == State::Ready && target == State::InProgress
}

/// The state a change requesting `requested` moves `issue` to. `Done` with
/// unpassed gates diverts to `Gated`, returning the gate refusal to report
/// after publishing (`@/inv/gate-semantics`).
fn derive_state_target(
    issue: &Issue,
    requested: State,
    evidence: &CapturedTransitionEvidence<'_>,
) -> Result<(State, Option<crate::errors::TransitionBlockedError>)> {
    if requested != State::Done || !issue.has_unpassed_gates() {
        return Ok((requested, None));
    }
    let blockers =
        issue::blocking_dependencies(issue, &evidence.issues.resolve_dependencies(issue));
    if !blockers.is_empty() {
        return Err(crate::errors::TransitionBlockedError::dependencies(
            issue.id.clone(),
            State::Done,
            issue.state,
            blockers,
        )
        .into());
    }
    Ok((
        State::Gated,
        Some(crate::errors::TransitionBlockedError::gates(
            issue.id.clone(),
            State::Done,
            State::Gated,
            unpassed_gate_blockers(issue, &evidence.graph.declarations.gates),
        )),
    ))
}

/// The full base a precheck-running state change reads before taking the
/// claims guard, because its precheck gates run outside the lock.
struct PrecheckPreflight {
    captured: gate_check::CapturedGateEvidence,
    image: crate::repository_state::RepositoryImage,
    /// The configuration assembled from `image`.
    config: crate::config::JitConfig,
    /// The active issues of `image`, parsed and indexed once for every
    /// preflight over it.
    issues: std::sync::Arc<crate::domain::queries::IndexedIssues>,
    /// The validation report of `image` its built-in prechecks share.
    validation: std::sync::Arc<gate_check::SharedValidation>,
    issue: Issue,
    registry: crate::declarations::GateRegistry,
}

/// What a state change reads before taking the claims guard: its resolved
/// target, lease policy, and the precheck base when the change runs prechecks.
struct StateChangePreflight {
    target: IssueId,
    enforcement_mode: crate::config::EnforcementMode,
    precheck: Option<PrecheckPreflight>,
}

/// The preflight's precheck runs as recorded under the lock, with their audit
/// events and whether a precheck refused the change.
#[derive(Default)]
struct RecordedPrechecks {
    runs: Vec<crate::domain::GateRunResult>,
    events: PhasedEvents,
    states: Vec<(GateKey, GateState)>,
    refused: bool,
}

impl RecordedPrechecks {
    /// Set the gate states the prechecks decided on each gate `issue` requires.
    fn record_on(&self, issue: &mut Issue) {
        issue.gates_status.extend(
            self.states
                .iter()
                .filter(|(key, _)| issue.gates_required.contains(key))
                .cloned(),
        );
    }

    /// The intents recording these runs on `issue`, a captured record the
    /// change publishes no update of; none when no precheck ran.
    fn recording_on(self, mut issue: Issue) -> Vec<crate::repository_state::MutationIntent> {
        if self.runs.is_empty() {
            return Vec::new();
        }
        self.record_on(&mut issue);
        std::iter::once(crate::repository_state::MutationIntent::UpdateIssue {
            issue: Box::new(issue),
        })
        .chain(self.intents())
        .collect()
    }

    fn intents(self) -> impl Iterator<Item = crate::repository_state::MutationIntent> {
        use crate::repository_state::MutationIntent;

        self.runs
            .into_iter()
            .map(|draft| MutationIntent::RecordGateRun {
                draft: Box::new(draft),
            })
            .chain(
                self.events
                    .into_iter()
                    .map(|(phase, event)| MutationIntent::RecordEvent {
                        phase,
                        event: Box::new(event),
                    }),
            )
    }
}

/// Record `cached`'s precheck runs for `planned`, the captured issue as the
/// change leaves it, marking each run moved when its inputs changed in
/// `comparison`'s image, whose configuration is `config`, since the preflight.
///
/// The evidence is recomputed only over inputs that image holds unchanged, the
/// issue record among them, so `planned` is the issue the preflight planned and
/// the image holds what its prechecks read.
fn record_captured_prechecks(
    cached: Option<&CachedPrecheckExecution>,
    expected: Option<&gate_check::CapturedGateEvidence>,
    comparison: &gate_check::EvidenceComparison<'_>,
    planned: &Issue,
    config: &crate::config::JitConfig,
    registry: &crate::declarations::GateRegistry,
) -> Result<RecordedPrechecks> {
    let (Some(cached), Some(expected)) = (cached, expected) else {
        return Ok(RecordedPrechecks::default());
    };
    let inputs_moved = expected.evidence != cached.evidence
        || !cached.evidence.matches(comparison)?
        || !cached.evidence.is_broad()
            && captured_precheck_evidence(
                comparison.image(),
                planned,
                config,
                registry,
                comparison.documents(planned),
            )?
            .evidence
                != cached.evidence;
    let runs = cached
        .execution
        .runs
        .iter()
        .cloned()
        .map(|mut run| {
            if inputs_moved {
                run.evaluation_stability = GateEvaluationStability::InputsMoved;
            }
            run
        })
        .collect::<Vec<_>>();
    let states = runs
        .iter()
        .map(|run| (run.gate_key.clone(), gate_check::gate_state_from_run(run)))
        .collect::<Vec<_>>();
    let events = runs
        .iter()
        .zip(&states)
        .map(|(run, (key, state))| {
            (
                1,
                if state.status == GateStatus::Passed {
                    EventBody::draft_gate_passed(planned.id.clone(), key.clone(), run.by.clone())
                } else {
                    EventBody::draft_gate_failed(planned.id.clone(), key.clone(), run.by.clone())
                },
            )
        })
        .collect();
    Ok(RecordedPrechecks {
        runs,
        events,
        states,
        refused: cached.execution.error.is_some(),
    })
}

/// The refusal a failed precheck execution recorded, consuming the execution.
fn take_precheck_refusal(cached: &mut Option<CachedPrecheckExecution>) -> anyhow::Error {
    cached
        .take()
        .and_then(|cached| cached.execution.error)
        .unwrap_or_else(|| anyhow!("precheck execution lost its recorded error"))
}

struct CapturedLifecycleOutcome {
    issue: Issue,
    changed: bool,
}

#[derive(Clone)]
struct CapturedFieldUpdate {
    issue_id: IssueId,
    title: Option<String>,
    description: Option<DescriptionUpdate>,
    priority: Option<Priority>,
    state: Option<State>,
    add_labels: Vec<String>,
    remove_labels: Vec<String>,
    append_label: Option<String>,
    content_format: Option<Option<crate::domain::ContentFormat>>,
    issue_type: Option<String>,
    add_gates: Vec<GateKey>,
    remove_gates: Vec<GateKey>,
    assignee: Option<crate::domain::Assignee>,
    unassign: bool,
    /// Removing a label the issue lacks is an error rather than a no-op.
    removed_labels_must_exist: bool,
    force: bool,
    enforce_lease: bool,
    /// Rejection: skips rule enforcement.
    rejection: bool,
}

impl CapturedFieldUpdate {
    /// The request a bulk update makes of one matched issue.
    fn bulk(issue_id: IssueId, operations: &UpdateOperations, force: bool) -> Result<Self> {
        Ok(Self {
            issue_id,
            title: None,
            description: None,
            priority: operations.priority,
            state: operations.state,
            add_labels: operations.add_labels.clone(),
            remove_labels: operations.remove_labels.clone(),
            append_label: None,
            content_format: None,
            issue_type: None,
            add_gates: operations.add_gates.clone(),
            remove_gates: operations.remove_gates.clone(),
            assignee: operations.assignee.clone(),
            unassign: operations.unassign,
            removed_labels_must_exist: false,
            force,
            enforce_lease: false,
            rejection: false,
        })
    }

    /// The standalone gate and assignee operations the update composes, in
    /// the order its CLI flags apply.
    fn issue_local_mutations(&self) -> Vec<CapturedIssueMutation> {
        let assignment = if self.unassign {
            Some(CapturedIssueMutation::Unassign)
        } else {
            self.assignee
                .clone()
                .map(|assignee| CapturedIssueMutation::Assign { assignee })
        };
        [
            (!self.add_gates.is_empty()).then(|| CapturedIssueMutation::AddGates {
                gate_keys: self.add_gates.clone(),
            }),
            (!self.remove_gates.is_empty()).then(|| CapturedIssueMutation::RemoveGates {
                gate_keys: self.remove_gates.clone(),
            }),
            assignment,
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    fn new(issue_id: IssueId) -> Self {
        Self {
            issue_id,
            title: None,
            description: None,
            priority: None,
            state: None,
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            append_label: None,
            content_format: None,
            issue_type: None,
            add_gates: Vec::new(),
            remove_gates: Vec::new(),
            assignee: None,
            unassign: false,
            removed_labels_must_exist: true,
            force: false,
            enforce_lease: false,
            rejection: false,
        }
    }

    /// Gate and assignee changes alone, as `issue update` applies them.
    fn issue_local(issue_id: IssueId, local: issue::IssueLocalUpdate) -> Self {
        Self {
            add_gates: local.add_gates,
            remove_gates: local.remove_gates,
            assignee: local.assignee,
            unassign: local.unassign,
            enforce_lease: true,
            ..Self::new(issue_id)
        }
    }

    /// Reject the issue, appending `resolution` when given.
    fn rejection(issue_id: IssueId, resolution: Option<String>) -> Self {
        Self {
            state: Some(State::Rejected),
            enforce_lease: true,
            rejection: true,
            append_label: resolution,
            ..Self::new(issue_id)
        }
    }
}

struct DerivedFieldUpdate {
    changed: bool,
    warnings: Vec<String>,
    local_outcomes: Vec<CapturedIssueMutationOutcome>,
    intents: Vec<crate::repository_state::MutationIntent>,
    error_after_apply: Option<crate::errors::TransitionBlockedError>,
}

#[derive(Debug)]
struct CapturedFieldUpdateOutcome {
    issue: Issue,
    warnings: Vec<String>,
    /// One outcome per [`CapturedFieldUpdate::issue_local_mutations`] entry, in order.
    local_outcomes: Vec<CapturedIssueMutationOutcome>,
}

fn derive_write_validation(
    issue: &Issue,
    declarations: &crate::repository_state::CapturedRepositoryDeclarations,
    force: bool,
) -> Result<WriteValidation> {
    let config = declarations.config();
    let repo_format = config.content_format();
    let strictness = config.strictness();
    let evaluation = crate::validation::evaluate_local(issue, &declarations.rules, repo_format)
        .map_err(|error| anyhow!("rule evaluation failed: {error}"))?
        .with_strictness(strictness);
    let blocking = evaluation.blocking_rules();
    if !blocking.is_empty() && !force {
        return Err(crate::errors::ValidationFailedError::new(
            evaluation
                .rejection_message()
                .unwrap_or_else(|| "blocked by validation rule(s)".to_string()),
        )
        .into());
    }
    Ok(WriteValidation {
        warnings: evaluation.warnings().into_iter().cloned().collect(),
        bypassed_rules: blocking,
    })
}

/// Derive one state transition without storage access.
fn derive_state_transition(
    mut issue: Issue,
    target: State,
    force: bool,
    evidence: CapturedTransitionEvidence<'_>,
) -> Result<DerivedStateTransition> {
    use crate::declarations::rules::{RuleScope, Severity};
    use std::collections::HashSet;

    let old_state = issue.state;
    if old_state == target {
        return Ok(DerivedStateTransition::Applied {
            issue: Box::new(issue),
            warnings: Vec::new(),
            events: Vec::new(),
            changed: false,
        });
    }

    let restores_done =
        old_state == State::Archived && target == State::Done && issue.is_effectively_terminal();
    if target != State::Rejected && target != State::Archived && !restores_done {
        let missing = issue
            .gates_required
            .iter()
            .filter(|key| !evidence.graph.declarations.gates.gates.contains_key(*key))
            .cloned()
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            return Err(crate::storage::GateNotFoundError::new(missing).into());
        }
    }

    let mut warnings = Vec::new();
    if old_state == State::Archived {
        if let Some(origin) = issue.archived_from.filter(|origin| target != *origin) {
            return Err(crate::errors::TransitionBlockedError::archived_revive(
                issue.id.clone(),
                target,
                origin,
            )
            .into());
        }
    }

    if matches!(target, State::Ready | State::Done) {
        let blockers =
            issue::blocking_dependencies(&issue, &evidence.issues.resolve_dependencies(&issue));
        if !blockers.is_empty() {
            return Err(crate::errors::TransitionBlockedError::dependencies(
                issue.id.clone(),
                target,
                old_state,
                blockers,
            )
            .into());
        }
        if target == State::Done && issue.has_unpassed_gates() {
            return Err(crate::errors::TransitionBlockedError::gates(
                issue.id.clone(),
                target,
                old_state,
                unpassed_gate_blockers(&issue, &evidence.graph.declarations.gates),
            )
            .into());
        }
    }

    let mut bypass_events = Vec::new();
    if !matches!(target, State::Rejected | State::Archived) {
        let mut projected = issue.clone();
        projected.state = target;
        let rules = evidence
            .graph
            .declarations
            .rules
            .rules
            .iter()
            .filter(|rule| rule.scope == RuleScope::Graph && rule.severity != Severity::Off)
            .filter(|rule| !rule.assert.is_repo_wide_at_transition())
            .filter(|rule| rule.when.matches(&projected))
            .collect::<Vec<_>>();
        if !rules.is_empty() {
            use crate::graph::Direction;

            let replaced = evidence
                .issues
                .replaced()
                .iter()
                .chain(std::iter::once(&projected))
                .cloned()
                .collect::<Vec<_>>();
            let projected_issues = evidence.issues.index().with(&replaced);
            let slice = std::iter::once(&projected)
                .chain(projected_issues.reach(&projected.id, Direction::Dependents, |_| true))
                .chain(projected_issues.reach(&projected.id, Direction::Dependencies, |_| true))
                .cloned()
                .collect::<Vec<_>>();
            let strictness = evidence.graph.declarations.config().strictness();
            let enforcing = rules
                .iter()
                .filter(|rule| rule.enforce)
                .map(|rule| rule.name.as_str())
                .collect::<HashSet<_>>();
            let findings = evidence
                .graph
                .evaluate_graph(&rules, &slice, projected_issues)?;
            let mut blocking = Vec::new();
            for finding in findings {
                let config_error = finding.is_config_error();
                let pertains = config_error || finding.issue_id.as_ref() == Some(&projected.id);
                if pertains
                    && strictness.blocks(
                        enforcing.contains(finding.finding.rule.as_str()),
                        finding.finding.severity,
                    )
                {
                    let message = if config_error {
                        format!(
                            "rule '{}' is misconfigured: {}; fix the rule or use --force",
                            finding.finding.rule, finding.finding.message
                        )
                    } else {
                        finding.finding.message.clone()
                    };
                    blocking.push((finding.finding.rule, message));
                } else {
                    warnings.push(format!(
                        "[{}] {}",
                        finding.finding.rule, finding.finding.message
                    ));
                }
            }
            if !blocking.is_empty() {
                let events = blocking
                    .iter()
                    .map(|(rule, _)| {
                        (
                            1,
                            if force {
                                EventBody::draft_graph_rule_bypassed(
                                    issue.id.clone(),
                                    target,
                                    rule.clone(),
                                )
                            } else {
                                EventBody::draft_transition_blocked(
                                    issue.id.clone(),
                                    target,
                                    rule.clone(),
                                )
                            },
                        )
                    })
                    .collect::<Vec<_>>();
                if force {
                    bypass_events = events;
                } else {
                    return Ok(DerivedStateTransition::GraphBlocked {
                        error: crate::errors::TransitionBlockedError::graph_rules(
                            issue.id.clone(),
                            target,
                            old_state,
                            blocking,
                        ),
                        events,
                    });
                }
            }
        }
    }

    issue.state = target;
    if target == State::Archived {
        issue.archived_from = Some(old_state);
    } else if old_state == State::Archived {
        issue.archived_from = None;
    }
    bypass_events.push((
        2,
        EventBody::draft_issue_state_changed(issue.id.clone(), old_state, target),
    ));
    if target == State::Done {
        bypass_events.push((3, EventBody::draft_issue_completed(issue.id.clone())));
    }
    Ok(DerivedStateTransition::Applied {
        issue: Box::new(issue),
        warnings,
        events: bypass_events,
        changed: true,
    })
}

/// The readiness changes a mutation publishes in its own plan.
struct DerivedReadiness {
    /// Each corrected record, then its events.
    intents: Vec<crate::repository_state::MutationIntent>,
    /// The first promotion a graph rule refused, reported after apply.
    error_after_apply: Option<crate::errors::TransitionBlockedError>,
}

impl DerivedReadiness {
    /// Whether `id`'s corrected record is among the intents, so the caller
    /// publishes no record of its own for it.
    fn corrects(&self, id: &IssueId) -> bool {
        self.intents.iter().any(|intent| {
            matches!(intent, crate::repository_state::MutationIntent::UpdateIssue { issue } if &issue.id == id)
        })
    }
}

/// Map readiness corrections to intents for `scope`.
fn derive_readiness_intents(
    base: &[Issue],
    projected: &[Issue],
    graph: &CapturedGraphEvidence<'_>,
    scope: ReadinessScope,
) -> Result<DerivedReadiness> {
    let index = crate::domain::queries::IssueIndex::new(projected);
    let corrections =
        crate::domain::queries::derive_indexed_readiness_corrections(base, index.view(), scope);
    derive_corrected_readiness(index.view(), corrections, graph)
}

/// Map `corrections` of `projected` to intents. Promotions pass graph rules;
/// refusals record `transition_blocked` and keep the record, while demotions
/// apply directly.
fn derive_corrected_readiness(
    projected: crate::domain::queries::IssueView<'_>,
    corrections: Vec<(IssueId, ReadinessCorrection)>,
    graph: &CapturedGraphEvidence<'_>,
) -> Result<DerivedReadiness> {
    use crate::repository_state::MutationIntent;

    let mut corrected_issues = projected.replaced().to_vec();
    let mut events = Vec::new();
    let mut updates = Vec::new();
    let mut error_after_apply = None;
    for (id, correction) in corrections {
        let issues = projected.index().with(&corrected_issues);
        let issue = issues
            .get(&id)
            .cloned()
            .ok_or_else(|| anyhow!("corrected issue {id} is not projected"))?;
        let corrected = match correction {
            ReadinessCorrection::Promote => {
                match derive_state_transition(
                    issue,
                    State::Ready,
                    false,
                    CapturedTransitionEvidence { issues, graph },
                )? {
                    DerivedStateTransition::Applied {
                        issue,
                        events: transition,
                        ..
                    } => {
                        events.extend(transition);
                        Some(*issue)
                    }
                    DerivedStateTransition::GraphBlocked {
                        error,
                        events: blocked,
                    } => {
                        events.extend(blocked);
                        error_after_apply = error_after_apply.or(Some(error));
                        None
                    }
                }
            }
            ReadinessCorrection::Demote => {
                events.push((
                    2,
                    EventBody::draft_issue_state_changed(id, issue.state, State::Backlog),
                ));
                Some(Issue {
                    state: State::Backlog,
                    ..issue
                })
            }
        };
        if let Some(corrected) = corrected {
            corrected_issues.push(corrected.clone());
            updates.push(MutationIntent::UpdateIssue {
                issue: Box::new(corrected),
            });
        }
    }
    updates.extend(
        events
            .into_iter()
            .map(|(phase, event)| MutationIntent::RecordEvent {
                phase,
                event: Box::new(event),
            }),
    );
    Ok(DerivedReadiness {
        intents: updates,
        error_after_apply,
    })
}

/// The readiness corrections replacing `updated`'s record in `base` demands
/// of the issues that change affects, read through `base`'s index.
fn derive_dependent_readiness(
    base: crate::domain::queries::IssueView<'_>,
    updated: &Issue,
    graph: &CapturedGraphEvidence<'_>,
) -> Result<DerivedReadiness> {
    let replaced = base
        .replaced()
        .iter()
        .chain(std::iter::once(updated))
        .cloned()
        .collect::<Vec<_>>();
    let projected = base.index().with(&replaced);
    let corrections = crate::domain::queries::derive_changed_readiness_corrections(
        projected,
        [(&updated.id, base.get(&updated.id))],
    );
    derive_corrected_readiness(projected, corrections, graph)
}

/// The new issues of `projected`, those absent from `base`, the readiness
/// derivation promotes. A draft has no prior state, so its caller sets it
/// `Ready` directly, with no state-change event or graph-rule transition.
fn derive_draft_promotions(
    base: &[Issue],
    projected: &[Issue],
) -> std::collections::HashSet<IssueId> {
    let existing = base
        .iter()
        .map(|issue| &issue.id)
        .collect::<std::collections::HashSet<_>>();
    crate::domain::queries::derive_readiness_corrections(base, projected, ReadinessScope::Affected)
        .into_iter()
        .filter(|(id, correction)| {
            *correction == ReadinessCorrection::Promote && !existing.contains(id)
        })
        .map(|(id, _)| id)
        .collect()
}

/// A field update's edits applied to one captured issue, before its state change.
struct ProjectedFieldUpdate {
    /// The issue after the staged standalone operations.
    original: Issue,
    /// The issue after every field edit.
    issue: Issue,
    staged: bool,
    events: PhasedEvents,
    local_outcomes: Vec<CapturedIssueMutationOutcome>,
}

/// Apply `request`'s field, gate, and assignee edits to `original`; the state
/// change and its prechecks read the result.
fn project_field_update(
    original: Issue,
    request: &CapturedFieldUpdate,
    registry: &crate::declarations::GateRegistry,
    context: &crate::repository_state::MutationContext,
) -> Result<ProjectedFieldUpdate> {
    // Gate and assignee changes apply through the standalone operations, which
    // record their events and report their outcomes.
    let (original, staged, events, local_outcomes) =
        request.issue_local_mutations().iter().try_fold(
            (original, false, Vec::new(), Vec::new()),
            |(issue, staged, mut events, mut outcomes), mutation| {
                let applied = apply_captured_issue_mutation(issue, registry, mutation, context)?;
                events.extend(applied.events);
                outcomes.push(applied.outcome);
                Ok::<_, anyhow::Error>((applied.issue, staged || applied.changed, events, outcomes))
            },
        )?;
    let mut issue = original.clone();
    if let Some(title) = &request.title {
        issue.title = title.clone();
    }
    if let Some(description) = &request.description {
        issue.description = description.clone().apply(&issue.description);
    }
    if let Some(priority) = request.priority {
        issue.priority = priority;
    }
    if let Some(content_format) = request.content_format {
        issue.content_format = content_format;
    }
    for label in &request.add_labels {
        if !issue.labels.contains(label) {
            issue.labels.push(label.clone());
        }
    }
    for label in &request.remove_labels {
        if request.removed_labels_must_exist && !issue.labels.contains(label) {
            return Err(crate::errors::NotFoundError::new(format!(
                "issue {} has no label '{label}' to remove",
                issue.id
            ))
            .into());
        }
        issue.labels.retain(|candidate| candidate != label);
    }
    if let Some(label) = &request.append_label {
        issue.labels.push(label.clone());
    }
    if let Some(kind) = &request.issue_type {
        issue
            .labels
            .retain(|label| !label_utils::is_type_label(label));
        issue.labels.push(label_utils::type_label(kind));
    }
    Ok(ProjectedFieldUpdate {
        original,
        issue,
        staged,
        events,
        local_outcomes,
    })
}

fn derive_field_update(
    projected: ProjectedFieldUpdate,
    request: &CapturedFieldUpdate,
    evidence: CapturedTransitionEvidence<'_>,
) -> Result<DerivedFieldUpdate> {
    use crate::repository_state::MutationIntent;

    let ProjectedFieldUpdate {
        original,
        mut issue,
        staged,
        mut events,
        local_outcomes,
    } = projected;
    let mut changed_fields = Vec::new();
    if issue.title != original.title {
        changed_fields.push("title".to_string());
    }
    if issue.description != original.description {
        changed_fields.push("description".to_string());
    }
    if issue.priority != original.priority {
        changed_fields.push("priority".to_string());
    }
    if issue.labels != original.labels {
        changed_fields.push("labels".to_string());
    }
    if issue.content_format != original.content_format {
        changed_fields.push("content_format".to_string());
    }

    let (target, gate_error) = match request.state {
        Some(requested) => {
            let (target, gate_error) = derive_state_target(&issue, requested, &evidence)?;
            (Some(target), gate_error)
        }
        None => (None, None),
    };

    let mut projected = issue.clone();
    if let Some(target) = target {
        projected.state = target;
    }
    let validation = match (&request.append_label, request.rejection) {
        (Some(_), _) | (None, true) => {
            let repo_format = evidence.graph.declarations.config().content_format();
            let evaluation = crate::validation::evaluate_local(
                &projected,
                &evidence.graph.declarations.rules,
                repo_format,
            )
            .map_err(|error| anyhow!("rule evaluation failed: {error}"))?;
            WriteValidation {
                warnings: evaluation
                    .findings()
                    .into_iter()
                    .filter(|finding| finding.severity != crate::declarations::rules::Severity::Off)
                    .cloned()
                    .collect(),
                bypassed_rules: Vec::new(),
            }
        }
        (None, false) => {
            derive_write_validation(&projected, evidence.graph.declarations, request.force)?
        }
    };
    if request.issue_type.is_some() {
        let repo_format = evidence.graph.declarations.config().content_format();
        let explicit_type = crate::validation::evaluate_local(
            &projected,
            &evidence.graph.declarations.rules,
            repo_format,
        )
        .map_err(|error| anyhow!("rule evaluation failed: {error}"))?;
        if let Some(finding) = explicit_type
            .findings()
            .into_iter()
            .find(|finding| finding.rule == "type-hierarchy-known")
        {
            return Err(crate::errors::ValidationFailedError::new(finding.message.clone()).into());
        }
    }

    let mut warnings = validation
        .warnings
        .iter()
        .map(|finding| format!("[{}] {}", finding.rule, finding.message))
        .collect::<Vec<_>>();
    if let Some(target) = target {
        match derive_state_transition(
            issue,
            target,
            request.force,
            CapturedTransitionEvidence { ..evidence },
        )? {
            DerivedStateTransition::Applied {
                issue: transitioned,
                warnings: transition_warnings,
                events: transition_events,
                ..
            } => {
                issue = *transitioned;
                warnings.extend(transition_warnings);
                events.extend(transition_events);
            }
            DerivedStateTransition::GraphBlocked {
                error,
                events: blocked_events,
            } => {
                return Ok(DerivedFieldUpdate {
                    changed: false,
                    warnings,
                    local_outcomes,
                    intents: blocked_events
                        .into_iter()
                        .map(|(phase, event)| MutationIntent::RecordEvent {
                            phase,
                            event: Box::new(event),
                        })
                        .collect(),
                    error_after_apply: Some(error),
                });
            }
        }
    }

    let changed = staged || !changed_fields.is_empty() || issue.state != original.state;
    if !changed_fields.is_empty() && request.append_label.is_none() {
        events.push((
            5,
            EventBody::draft_issue_updated(
                issue.id.clone(),
                "issue-update".to_string(),
                changed_fields,
            ),
        ));
    }
    events.extend(validation.bypassed_rules.into_iter().map(|rule| {
        (
            9,
            EventBody::draft_local_rule_bypassed(issue.id.clone(), rule),
        )
    }));
    let readiness = derive_dependent_readiness(evidence.issues, &issue, evidence.graph)?;
    let intents = changed
        .then(|| MutationIntent::UpdateIssue {
            issue: Box::new(issue),
        })
        .into_iter()
        .chain(
            events
                .into_iter()
                .map(|(phase, event)| MutationIntent::RecordEvent {
                    phase,
                    event: Box::new(event),
                }),
        )
        .chain(readiness.intents)
        .collect();
    Ok(DerivedFieldUpdate {
        changed,
        warnings,
        local_outcomes,
        intents,
        error_after_apply: gate_error.or(readiness.error_after_apply),
    })
}

/// [`derive_field_update`] of `projected`, the edits `request` makes to
/// `issue`, its captured record, recording the precheck runs `recorded` holds.
/// A change that publishes no record of its own still records the gate states
/// its prechecks set.
fn derive_prechecked_field_update(
    issue: Issue,
    mut projected: ProjectedFieldUpdate,
    recorded: RecordedPrechecks,
    request: &CapturedFieldUpdate,
    evidence: CapturedTransitionEvidence<'_>,
) -> Result<DerivedFieldUpdate> {
    use crate::repository_state::MutationIntent;

    recorded.record_on(&mut projected.issue);
    let target = issue.id.clone();
    let prechecked = (!recorded.runs.is_empty()).then(|| {
        let mut issue = issue;
        recorded.record_on(&mut issue);
        issue
    });
    let mut derived = derive_field_update(projected, request, evidence)?;
    if let Some(prechecked) = prechecked {
        let updates_target = derived.intents.iter().any(
            |intent| matches!(intent, MutationIntent::UpdateIssue { issue } if issue.id == target),
        );
        derived.intents = (!updates_target)
            .then(|| MutationIntent::UpdateIssue {
                issue: Box::new(prechecked),
            })
            .into_iter()
            .chain(recorded.intents())
            .chain(std::mem::take(&mut derived.intents))
            .collect();
        derived.changed = true;
    }
    Ok(derived)
}

/// Derive the full-record low-level intent and its audit events from one captured
/// issue. Keeping this pure makes the retry contract directly testable: every
/// attempt receives the new image's record and cannot retain an ambient preimage.
fn derive_captured_issue_mutation(
    issue: Issue,
    registry: &crate::declarations::GateRegistry,
    request: &CapturedIssueMutation,
    context: &crate::repository_state::MutationContext,
) -> Result<DerivedCapturedIssueMutation> {
    use crate::repository_state::MutationIntent;

    let AppliedIssueMutation {
        issue,
        outcome,
        events,
        gate_runs,
        changed,
    } = apply_captured_issue_mutation(issue, registry, request, context)?;
    let intents = if changed {
        std::iter::once(MutationIntent::UpdateIssue {
            issue: Box::new(issue),
        })
        .chain(
            gate_runs
                .into_iter()
                .map(|draft| MutationIntent::RecordGateRun {
                    draft: Box::new(draft),
                }),
        )
        .chain(
            events
                .into_iter()
                .map(|(phase, event)| MutationIntent::RecordEvent {
                    phase,
                    event: Box::new(event),
                }),
        )
        .collect()
    } else {
        Vec::new()
    };
    Ok(DerivedCapturedIssueMutation { outcome, intents })
}

/// One issue-local operation applied to a captured record, with its audit events
/// and the gate-run records it publishes.
struct AppliedIssueMutation {
    issue: Issue,
    outcome: CapturedIssueMutationOutcome,
    events: Vec<(u8, EventBody)>,
    gate_runs: Vec<crate::domain::GateRunResult>,
    changed: bool,
}

fn apply_captured_issue_mutation(
    mut issue: Issue,
    registry: &crate::declarations::GateRegistry,
    request: &CapturedIssueMutation,
    context: &crate::repository_state::MutationContext,
) -> Result<AppliedIssueMutation> {
    let mut gate_runs = Vec::new();
    let (outcome, events, changed) = match request {
        CapturedIssueMutation::Assign { assignee, .. } => {
            if issue.assignee.as_ref() == Some(assignee) {
                (CapturedIssueMutationOutcome::Unchanged, Vec::new(), false)
            } else {
                issue.assignee = Some(assignee.clone());
                let event = EventBody::draft_issue_claimed(issue.id.clone(), assignee.clone());
                (
                    CapturedIssueMutationOutcome::Changed,
                    vec![(1, event)],
                    true,
                )
            }
        }
        CapturedIssueMutation::Unassign => {
            if issue.assignee.is_none() {
                (CapturedIssueMutationOutcome::Unchanged, Vec::new(), false)
            } else {
                issue.assignee = None;
                let event = EventBody::draft_issue_updated(
                    issue.id.clone(),
                    "issue-unassign".to_string(),
                    vec!["assignee".to_string()],
                );
                (
                    CapturedIssueMutationOutcome::Changed,
                    vec![(1, event)],
                    true,
                )
            }
        }
        CapturedIssueMutation::AddGates { gate_keys, .. } => {
            let missing = gate_keys
                .iter()
                .filter(|key| !registry.gates.contains_key(key))
                .cloned()
                .collect::<Vec<_>>();
            if !missing.is_empty() {
                return Err(crate::storage::GateNotFoundError::new(missing).into());
            }
            let mut added = Vec::new();
            let mut already_exist = Vec::new();
            for key in gate_keys {
                if issue.gates_required.contains(key) {
                    already_exist.push(key.clone());
                    continue;
                }
                issue.gates_required.push(key.clone());
                issue.gates_status.entry(key.clone()).or_insert(GateState {
                    status: GateStatus::Pending,
                    updated_by: None,
                    updated_at: chrono::DateTime::default(),
                    run_id: None,
                });
                added.push(key.clone());
            }
            let events = added
                .iter()
                .filter_map(|key| registry.gates.get(key))
                .map(|gate| {
                    (
                        1,
                        EventBody::draft_gate_added(issue.id.clone(), gate.key.clone()),
                    )
                })
                .collect();
            let changed = !added.is_empty();
            (
                CapturedIssueMutationOutcome::GatesAdded {
                    added,
                    already_exist,
                },
                events,
                changed,
            )
        }
        CapturedIssueMutation::RemoveGates { gate_keys, .. } => {
            let mut removed = Vec::new();
            let mut not_found = Vec::new();
            for key in gate_keys {
                if !issue.gates_required.contains(key) {
                    not_found.push(key.clone());
                    continue;
                }
                issue.gates_required.retain(|required| required != key);
                issue.gates_status.remove(key);
                removed.push(key.clone());
            }
            let events = removed
                .iter()
                .map(|key| {
                    (
                        1,
                        EventBody::draft_gate_removed(issue.id.clone(), key.clone()),
                    )
                })
                .collect();
            let changed = !removed.is_empty();
            (
                CapturedIssueMutationOutcome::GatesRemoved { removed, not_found },
                events,
                changed,
            )
        }
        CapturedIssueMutation::SetManualGateStatus {
            gate_key,
            status,
            by,
            ..
        } => {
            if !matches!(status, GateStatus::Passed | GateStatus::Failed) {
                return Err(anyhow!("manual gate status must be passed or failed"));
            }
            if !issue.gates_required.contains(gate_key) {
                return Err(gate::GateNotRequiredError {
                    issue_id: issue.id.clone(),
                    gate_key: gate_key.clone(),
                }
                .into());
            }
            let gate = registry
                .gates
                .get(gate_key)
                .ok_or_else(|| crate::storage::GateNotFoundError::single(gate_key))?;
            if gate.mode == GateMode::Auto {
                return Err(anyhow!(
                    "Gate '{}' is automated and cannot be manually changed. Use 'jit gate evaluate {} {}' to run the checker.",
                    gate_key,
                    issue.id,
                    gate_key
                ));
            }
            let run_id = context.gate_run_id_at(0);
            let replacement = GateState {
                status: *status,
                updated_by: by.clone(),
                updated_at: chrono::DateTime::default(),
                run_id: Some(run_id.clone()),
            };
            issue.gates_status.insert(gate_key.clone(), replacement);
            let event = match status {
                GateStatus::Passed => {
                    EventBody::draft_gate_passed(issue.id.clone(), gate.key.clone(), by.clone())
                }
                GateStatus::Failed => {
                    EventBody::draft_gate_failed(issue.id.clone(), gate.key.clone(), by.clone())
                }
                GateStatus::Pending => unreachable!("validated manual gate evidence status"),
            };
            gate_runs.push(crate::domain::GateRunResult::attestation(
                &run_id,
                &issue.id,
                &gate.key,
                gate.stage,
                *status,
                by.as_ref(),
            ));
            (
                CapturedIssueMutationOutcome::Changed,
                vec![(1, event)],
                true,
            )
        }
    };
    Ok(AppliedIssueMutation {
        issue,
        outcome,
        events,
        gate_runs,
        changed,
    })
}

/// The unpassed gates of `issue` paired with their current status and registry
/// mode, in the order [`Issue::get_unpassed_gates`] reports them.
///
/// A required gate with no recorded run counts as [`GateStatus::Pending`]. A
/// gate key missing from `registry` (should not normally happen) defaults to
/// [`GateMode::Manual`], matching [`GateOps::pass_gate`]'s own
/// fallback: an unregistered gate never matches the `Auto` branch there
/// either, so it is treated as requiring `--by` just the same. Shared by the
/// transition guard and the gate-diversion path so both describe a
/// gate-blocked completion with the same blockers, and so the remediation
/// hint can name the `--by <attestor>` form for a manual gate (jit:1d59070d
/// REQ-03).
fn unpassed_gate_blockers(
    issue: &Issue,
    registry: &crate::declarations::GateRegistry,
) -> Vec<(GateKey, GateStatus, GateMode)> {
    issue
        .get_unpassed_gates()
        .into_iter()
        .map(|gate_key| {
            let status = issue
                .gates_status
                .get(&gate_key)
                .map(|gate| gate.status)
                .unwrap_or(GateStatus::Pending);
            let mode = registry
                .gates
                .get(&gate_key)
                .map(|gate| gate.mode)
                .unwrap_or(GateMode::Manual);
            (gate_key, status, mode)
        })
        .collect()
}

/// Information about a git commit
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct CommitInfo {
    pub sha: String,
    pub author: String,
    pub date: String,
    pub message: String,
}

/// Status summary for all issues
#[derive(Debug)]
pub struct StatusSummary {
    pub backlog: usize,
    pub ready: usize,
    pub in_progress: usize,
    pub gated: usize,
    pub done: usize,
    pub rejected: usize,
    pub blocked: usize,
    pub total: usize,
}

/// Collection key of [`DocumentListResult`].
pub enum DocumentsKey {}

impl CollectionKey for DocumentsKey {
    const KEY: &'static str = "documents";
    const SCHEMA_NAME: Option<&'static str> = Some("DocumentListResult");
}

/// An issue's document listing: owned files and external references.
pub type DocumentListResult =
    ListEnvelope<DocumentsKey, crate::domain::issue_documents::ListedDocument, DocumentListScope>;

/// The issue a [`DocumentListResult`] lists documents of.
#[derive(Debug, Serialize, JsonSchema)]
pub struct DocumentListScope {
    pub issue_id: IssueId,
}

/// Git history for a document
#[derive(Debug, Serialize, JsonSchema)]
pub struct DocumentHistory {
    pub path: String,
    pub commits: Vec<CommitInfo>,
}

/// Collection key of [`AssetListResult`].
pub enum AssetsKey {}

impl CollectionKey for AssetsKey {
    const KEY: &'static str = "assets";
    const SCHEMA_NAME: Option<&'static str> = Some("AssetListResult");
}

/// Result of listing assets for a document
pub type AssetListResult = ListEnvelope<AssetsKey, crate::document::Asset, AssetListScope>;

/// Fields of an [`AssetListResult`] beside its `assets`.
#[derive(Debug, Serialize, JsonSchema)]
pub struct AssetListScope {
    /// Worktree root the human rendering checks asset paths against.
    #[serde(skip)]
    pub worktree_root: std::path::PathBuf,
    pub issue_id: IssueId,
    pub document_path: String,
    pub summary: AssetSummary,
}

/// Document content display result
#[derive(Debug, Serialize, JsonSchema)]
pub struct DocumentContentResult {
    pub path: String,
    pub label: Option<String>,
    pub commit: String,
    pub doc_type: Option<String>,
    pub content: String,
}

/// Document diff result
#[derive(Debug, Serialize, JsonSchema)]
pub struct DocumentDiffResult {
    pub path: String,
    pub from_commit: String,
    pub to_commit: String,
    pub diff: String,
}

/// Result of adding a document reference
#[derive(Debug, Serialize, JsonSchema)]
pub struct DocumentAddResult {
    pub issue_id: IssueId,
    pub document: crate::domain::DocumentReference,
    /// `true` when `path` was already linked to the issue and this call
    /// refreshed that entry in place; `false` when it appended a new one.
    pub updated: bool,
}

/// Result of removing a document reference
#[derive(Debug, Serialize, JsonSchema)]
pub struct DocumentRemoveResult {
    pub issue_id: IssueId,
    pub path: String,
}

/// Summary of asset counts by category
#[derive(Debug, Serialize, JsonSchema)]
pub struct AssetSummary {
    pub total: usize,
    pub per_doc: usize,
    pub shared: usize,
    pub external: usize,
    pub missing: usize,
}

/// Result of exporting a snapshot
#[derive(Debug, Serialize, JsonSchema)]
pub struct SnapshotExportResult {
    pub path: String,
    pub issue_count: usize,
    pub document_count: usize,
    pub format: String,
    pub size_bytes: Option<u64>,
}

/// Result of checking document links
#[derive(Debug, Serialize, JsonSchema)]
pub struct LinkCheckResult {
    pub valid: bool,
    pub errors: Vec<serde_json::Value>,
    pub link_warnings: Vec<serde_json::Value>,
    #[serde(skip)]
    pub scope: String,
    pub summary: LinkCheckSummary,
}

/// Summary of link check results
#[derive(Debug, Serialize, JsonSchema)]
pub struct LinkCheckSummary {
    pub total_documents: usize,
    pub valid: usize,
    pub errors: usize,
    pub warnings: usize,
}

/// How `jit dep add` treats an edge that would break transitive reduction.
///
/// Cycle detection is a write-time guard (@/inv/dag-acyclic); this policy makes the
/// transitive-reduction property a write-time guard too, closing the asymmetry
/// where a redundant edge was written silently and only rejected at a later
/// `jit validate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RedundancyPolicy {
    /// Reject the add, naming the offending edge pair (nonzero exit). Default.
    #[default]
    Reject,
    /// Add the edge and drop the now-redundant edge(s) in the same operation,
    /// leaving the graph transitively reduced.
    Reduce,
}

/// Outcome of the unified write-time validation pass.
///
/// Derived from the captured declaration bundle before an issue is persisted. It
/// carries the non-blocking warnings and the `enforce` rules bypassed by a forced
/// write. Bypass events are emitted only by the same captured mutation, so a
/// failed save never leaves a false audit entry.
#[derive(Debug, Clone, Default)]
pub struct WriteValidation {
    /// Local-rule findings that do not block the write, to surface to the caller.
    pub warnings: Vec<crate::validation::Finding>,
    /// Names of `enforce` rules whose blocking findings were overridden by
    /// `--force`. One [`EventBody::LocalRuleBypassed`] must be logged per entry,
    /// AFTER the write commits.
    pub bypassed_rules: Vec<String>,
}

type PhasedEvents = Vec<(u8, EventBody)>;

/// Convert repo-relative planned changes into a canonical overlay-override map.
///
/// Each `(repo-relative path, Some(bytes) | None)` becomes a
/// `(VirtualPath, Some|None)` entry (`.jit/...` is `Data`, everything else
/// `Worktree`) suitable for
/// [`apply_overlay`](crate::repository_state::apply_overlay) and the overlaid
/// validation capture. Production init/profile now compose typed deltas directly;
/// this remains as a proposed-overlay test helper for validation/gate-check suites
/// that need a compact `.jit`-prefix path adapter.
#[cfg(test)]
pub(crate) fn overrides_from_repo_changes(
    layout: &crate::repository_state::RepositoryLayout,
    changes: impl IntoIterator<Item = (std::path::PathBuf, Option<Vec<u8>>)>,
) -> Result<std::collections::BTreeMap<crate::repository_state::VirtualPath, Option<Vec<u8>>>> {
    changes
        .into_iter()
        .map(|(path, value)| {
            let repo_rel = path.to_string_lossy();
            let vpath = layout.classify_repository_relative(repo_rel.as_ref())?;
            Ok((vpath, value))
        })
        .collect()
}

/// Read a repo-relative path's bytes from the captured image.
///
/// A `.jit/`-prefixed path is a `Data(...)` entry and every other repo-relative
/// path a `Worktree(...)` entry, matching the materialization producers' mapping.
/// `Ok(None)` when the captured entry is absent or not a file.
fn image_repo_bytes(
    image: &crate::repository_state::RepositoryImage,
    repo_rel: &str,
) -> Result<Option<Vec<u8>>> {
    let vpath = image.layout().classify_repository_relative(repo_rel)?;
    Ok(image.file_bytes(&vpath)?.map(<[u8]>::to_vec))
}

/// Read a known virtual path from the captured image.
pub(crate) fn image_virtual_bytes(
    image: &crate::repository_state::RepositoryImage,
    path: &crate::repository_state::VirtualPath,
) -> Result<Option<Vec<u8>>> {
    Ok(image.file_bytes(path)?.map(<[u8]>::to_vec))
}

/// Parse the issues the captured listing names, in listing order, reporting a
/// missing record as issue-not-found.
fn captured_active_issues(image: &crate::repository_state::RepositoryImage) -> Result<Vec<Issue>> {
    captured_issues(image, &crate::repository_state::captured_issue_ids(image)?)
}

/// [`captured_active_issues`] beside the JSON value each record decoded from.
fn captured_active_records(
    image: &crate::repository_state::RepositoryImage,
) -> Result<Vec<(Issue, serde_json::Value)>> {
    captured_records(image, &crate::repository_state::captured_issue_ids(image)?)
}

/// Parse the captured records of `ids`, in the order given, reporting a
/// missing record as issue-not-found.
fn captured_issues(
    image: &crate::repository_state::RepositoryImage,
    ids: &[crate::domain::identity::IssueId],
) -> Result<Vec<Issue>> {
    captured_records(image, ids)
        .map(|records| records.into_iter().map(|(issue, _)| issue).collect())
}

/// [`captured_issues`] beside the JSON value each record decoded from.
fn captured_records(
    image: &crate::repository_state::RepositoryImage,
    ids: &[crate::domain::identity::IssueId],
) -> Result<Vec<(Issue, serde_json::Value)>> {
    use crate::repository_state::parse_issue_records;

    parse_issue_records(ids, crate::repository_state::image_issue_bytes(image))
        .map_err(captured_records_error)
}

/// A captured-record decode failure, reporting a missing record as issue-not-found.
fn captured_records_error(error: crate::repository_state::IssueRecordsError) -> anyhow::Error {
    match error {
        crate::repository_state::IssueRecordsError::Missing(id) => {
            crate::storage::IssueNotFoundError::new(id).into()
        }
        error => error.into(),
    }
}

/// Each required gate of `issue` paired with the record path of the run its
/// state names, the only runs a history-consuming checker reads.
fn named_gate_run_records(
    issue: &Issue,
) -> impl Iterator<
    Item = (
        &GateKey,
        &crate::domain::identity::GateRunId,
        crate::repository_state::VirtualPath,
    ),
> {
    issue.gates_required.iter().filter_map(|key| {
        let run_id = issue.gates_status.get(key)?.run_id.as_ref()?;
        Some((
            key,
            run_id,
            crate::repository_state::VirtualPath::gate_run_record(&issue.id, run_id),
        ))
    })
}

/// Add the gate-run root and its complete listing to `spec`, then each issue
/// directory it names with its listing, then each record those listings name.
/// Names that are not issue ids, `verdicts` among them, and names not of the
/// form `<run-id>.json` are evidence only through their listing, matching the
/// typed reader. The verdict records are discovered the same way: the
/// `verdicts` directory and its listing, each gate-key directory it names and
/// its listing, then each record named there.
fn discover_gate_records(
    image: &crate::repository_state::RepositoryImage,
    spec: &mut crate::repository_state::CaptureSpec,
) -> Result<()> {
    use crate::repository_state::VirtualPath;

    let root = VirtualPath::GATE_RUNS;
    spec.discover_paths([root.clone()])?;
    spec.discover_listing(root.clone())?;
    if let Some(listing) = image.directory_listings().get(&root) {
        spec.discover_paths(
            listing
                .names()
                .iter()
                .filter_map(|name| IssueId::try_from(name.as_str()).ok())
                .map(|issue| VirtualPath::gate_run_issue_directory(&issue)),
        )?;
    }
    spec.discover_listings(
        crate::repository_state::captured_gate_run_issue_ids(image)
            .unwrap_or_default()
            .iter()
            .map(VirtualPath::gate_run_issue_directory),
    )?;
    spec.discover_paths(
        crate::repository_state::captured_gate_run_ids(image)
            .iter()
            .map(|(issue, run)| VirtualPath::gate_run_record(issue, run)),
    )?;
    let verdicts = VirtualPath::GATE_VERDICTS;
    spec.discover_paths([verdicts.clone()])?;
    spec.discover_listing(verdicts.clone())?;
    if let Some(listing) = image.directory_listings().get(&verdicts) {
        spec.discover_paths(
            listing
                .names()
                .iter()
                .filter_map(|name| crate::domain::identity::GateKey::try_from(name.as_str()).ok())
                .map(|key| VirtualPath::gate_verdict_directory(&key)),
        )?;
    }
    spec.discover_listings(
        crate::repository_state::captured_gate_verdict_keys(image)
            .iter()
            .map(VirtualPath::gate_verdict_directory),
    )?;
    spec.discover_paths(crate::repository_state::captured_gate_verdict_records(
        image,
    ))?;
    Ok(())
}

/// `id` when `issues` holds it, by one pass over `issues`: the lookup of a
/// command resolving a single target. Resolution per target, as a batch does,
/// goes through [`crate::domain::queries::IdIndex`].
fn require_issue_in_capture(issues: &[Issue], id: &IssueId) -> Result<IssueId> {
    crate::domain::queries::note_repository_pass(issues.len());
    issues
        .iter()
        .find(|issue| &issue.id == id)
        .map(|issue| issue.id.clone())
        .ok_or_else(|| crate::storage::IssueNotFoundError::new(id.clone()).into())
}

pub(crate) fn configuration_argument_error(
    error: impl std::fmt::Display,
) -> crate::errors::InvalidArgumentError {
    crate::errors::InvalidArgumentError::new(format!("invalid .jit/config.toml: {error}"))
}

/// Executes CLI commands with business logic and validation.
///
/// Generic over storage backend to support different implementations
/// (JSON files, SQLite, in-memory, etc.).
pub struct CommandExecutor<S: IssueStore> {
    storage: S,
    invocation_dir: Option<std::path::PathBuf>,
    /// The canonical repository layout every session this executor opens mutates
    /// through.
    ///
    /// This is the PERMANENT construction seam of the executor boundary, not an
    /// interim shim: the executor is constructed with its canonical layout at
    /// startup (from the CLI's Git-optional worktree root and selected data root,
    /// or a fixture layout in tests), and every session-opening command opens
    /// `open_mutation_session` for exactly this layout. The layout always arrives
    /// from the construction boundary and is never inferred from the storage
    /// parent (the layout authority forbids that). Deepening this seam to a fully
    /// retained mutation session — reentrant only for this same canonical layout
    /// (`@/inv` layout coherence) — changes what the executor holds internally, not
    /// these call sites. `None` only when no layout was supplied; a session-opening
    /// command then reports a wiring error rather than proceeding.
    layout: Option<crate::repository_state::RepositoryLayout>,
    /// Dispatch-owned worktree classification used by lifecycle lease checks.
    ///
    /// This is the same selected-data-root authority used by claim commands.
    /// The CLI injects its dispatch-time value; non-dispatch library callers
    /// lazily derive it from their selected repository layout.
    worktree_paths: OnceLock<Result<crate::storage::WorktreePaths, String>>,
    /// Leftover redo records the opening of this repository applied.
    recovered_records: usize,
}

impl<S: IssueStore> CommandExecutor<S> {
    /// Create a new command executor with the given storage
    pub fn new(storage: S) -> Self {
        Self {
            storage,
            invocation_dir: None,
            layout: None,
            worktree_paths: OnceLock::new(),
            recovered_records: 0,
        }
    }

    /// Supply the invocation directory captured by the caller, independently of storage.
    pub fn with_invocation_dir(mut self, directory: impl Into<std::path::PathBuf>) -> Self {
        self.invocation_dir = Some(directory.into());
        self
    }

    /// Construct this executor over its canonical [`crate::repository_state::RepositoryLayout`].
    ///
    /// The permanent construction surface for the layout every session-opening
    /// command mutates through (see the `layout` field). The CLI
    /// supplies it at startup from the Git-optional worktree root plus the selected
    /// data root; tests supply a fixture layout over a temporary worktree.
    pub fn with_layout(
        mut self,
        layout: crate::repository_state::RepositoryLayout,
    ) -> Result<Self> {
        self.storage.configure_repository_layout(&layout)?;
        self.layout = Some(layout);
        Ok(self)
    }

    /// Construct this executor with the selected data root's worktree authority.
    pub fn with_worktree_paths(mut self, paths: crate::storage::WorktreePaths) -> Self {
        self.worktree_paths = OnceLock::from(Ok(paths));
        self
    }

    /// Record the leftover redo records startup recovery applied.
    pub(crate) fn with_recovered_records(mut self, count: usize) -> Self {
        self.recovered_records = count;
        self
    }

    /// This executor serving another command, whose declarations parse
    /// through `memo`.
    pub fn with_declaration_memo(
        &self,
        memo: std::sync::Arc<crate::declarations::DeclarationMemo>,
    ) -> Self
    where
        S: crate::storage::RepositoryStateStore,
    {
        Self {
            storage: self.storage.with_declaration_memo(memo),
            invocation_dir: self.invocation_dir.clone(),
            layout: self.layout.clone(),
            worktree_paths: self.worktree_paths.clone(),
            recovered_records: self.recovered_records,
        }
    }

    /// Return supplied worktree authority, or undiscovered non-Git paths.
    pub(crate) fn require_worktree_paths(&self) -> Result<&crate::storage::WorktreePaths> {
        self.worktree_paths
            .get_or_init(|| {
                let (data_root, worktree_root) = self.layout.as_ref().map_or_else(
                    || {
                        let data_root = self.storage.root();
                        let worktree_root = data_root.parent().unwrap_or(data_root);
                        (data_root, worktree_root)
                    },
                    |layout| (layout.data_root(), layout.worktree_root()),
                );
                Ok(crate::storage::WorktreePaths::non_git(
                    data_root,
                    worktree_root,
                ))
            })
            .as_ref()
            .map_err(|message| anyhow!("{message}"))
    }

    /// The repository's declaration files, and the rule schemas `rules.toml`
    /// names, captured in one read-driver snapshot and parsed once.
    pub(crate) fn captured_declarations(
        &self,
    ) -> Result<crate::repository_state::CapturedRepositoryDeclarations>
    where
        S: crate::storage::RepositoryStateStore,
    {
        self.captured_declarations_with(|_| Ok(Vec::new()))
            .map(|(declarations, _)| declarations)
    }

    /// [`captured_declarations`](Self::captured_declarations) plus the files
    /// `sources` names from the parsed declarations, captured in the same
    /// snapshot; the returned image holds their bytes.
    pub(crate) fn captured_declarations_with(
        &self,
        sources: impl Fn(
            &crate::repository_state::CapturedRepositoryDeclarations,
        ) -> Result<Vec<crate::repository_state::VirtualPath>>,
    ) -> Result<(
        crate::repository_state::CapturedRepositoryDeclarations,
        crate::repository_state::RepositoryImage,
    )>
    where
        S: crate::storage::RepositoryStateStore,
    {
        use crate::repository_state::{CaptureSpec, VirtualPath};

        let layout = self.require_layout()?;
        with_read_session(&self.storage, &layout, "declaration read", |session| {
            let spec =
                CaptureSpec::new(VirtualPath::DECLARATION_FILES, DECLARATION_CAPTURE_BUDGET)?;
            let mut derived = None;
            let Some(image) = capture_discovering(session, spec, |image, spec| {
                let before = spec.clone();
                spec.discover_paths(rule_schema_paths(image)?)?;
                // The declarations parse once every named schema is captured.
                if *spec != before {
                    return Ok(());
                }
                let declarations = crate::repository_state::declarations_from_image(image)?;
                spec.discover_paths(sources(&declarations)?)?;
                derived = Some(declarations);
                Ok(())
            })?
            else {
                return Ok(None);
            };
            // The final round derived from the returned image; no later round follows it.
            let declarations = derived
                .ok_or_else(|| anyhow!("declaration discovery ended without deriving a bundle"))?;
            Ok(Some((declarations, image)))
        })
    }

    /// The canonical mutation layout, or a typed error when none was supplied.
    ///
    /// A session-opening command needs an explicit worktree/data-root layout; a
    /// missing one is a construction-wiring error, reported rather than inferred
    /// from the storage parent.
    pub(crate) fn require_layout(&self) -> Result<crate::repository_state::RepositoryLayout> {
        self.repository_layout().cloned()
    }

    /// Explicit repository layout selected when this executor was constructed.
    pub(crate) fn repository_layout(&self) -> Result<&crate::repository_state::RepositoryLayout> {
        self.layout
            .as_ref()
            .ok_or_else(|| anyhow!("no repository layout configured for this command"))
    }

    /// Capture, finalize, and publish one typed repository export intent.
    pub(crate) fn publish_repository_export(
        &self,
        layout: &crate::repository_state::RepositoryLayout,
        intent: &crate::repository_state::RepositoryExportIntent,
        budget: crate::repository_state::CaptureBudget,
    ) -> Result<()>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let context = production_mutation_context();
        with_mutation_session(&self.storage, layout, "repository export", |session| {
            Ok(
                match derive_repository_export(session, intent, budget, &context)? {
                    Some(plan) => SessionStep::Apply(plan, ()),
                    None => SessionStep::Retry,
                },
            )
        })
    }

    /// Capture and finalize one repository export without publishing it.
    pub(crate) fn plan_repository_export(
        &self,
        layout: &crate::repository_state::RepositoryLayout,
        intent: &crate::repository_state::RepositoryExportIntent,
        budget: crate::repository_state::CaptureBudget,
    ) -> Result<()>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let context = crate::repository_state::MutationContext::preview();
        with_read_session(
            &self.storage,
            layout,
            "repository export planning",
            |session| Ok(derive_repository_export(session, intent, budget, &context)?.map(|_| ())),
        )
    }

    /// Publish a manual gate's `status` attested `by`, rebased on a freshly
    /// captured issue record, declarations and event log.
    ///
    /// A conflict reopens a session and derives again under a fresh context,
    /// so an attestation's run identity and time are sampled under the write
    /// lock that publishes them. The target's lease is checked in that session
    /// under a claims guard taken before it, by the captured enforcement mode;
    /// the outcome carries its warnings.
    fn publish_captured_issue_mutation(
        &self,
        issue_id: IssueId,
        gate_key: GateKey,
        status: GateStatus,
        by: Option<crate::domain::Assignee>,
    ) -> Result<Vec<String>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        use crate::repository_state::{finalize, CaptureSpec, RepositoryEntry, VirtualPath};
        use std::collections::BTreeSet;

        let request = CapturedIssueMutation::SetManualGateStatus {
            gate_key,
            status,
            by,
        };
        let layout = self.require_layout()?;
        let claims_guard = claims_mutation_guard(self.require_worktree_paths()?)?;
        with_mutation_session(&self.storage, &layout, "manual gate status", |session| {
            let context = production_mutation_context();
            let run_paths = gate_run_record_paths(&context, &issue_id, 0..1);
            let mut paths = BTreeSet::from(VirtualPath::DECLARATION_FILES);
            paths.insert(VirtualPath::issue_record(&issue_id));
            paths.extend(run_paths.iter().cloned());
            let base = issue_mutation_capture_budget();
            let budget = crate::repository_state::CaptureBudget {
                max_depth: run_paths
                    .iter()
                    .map(|path| path.relative().depth())
                    .fold(base.max_depth, usize::max),
                ..base
            };
            let mut spec = CaptureSpec::new(paths, budget)?;
            spec.discover_tail(VirtualPath::EVENTS)?;
            let Some(image) = capture_discovering(session, spec, |image, spec| {
                Ok(spec.discover_paths(rule_schema_paths(image)?)?)
            })?
            else {
                return Ok(SessionStep::Retry);
            };
            let issue_path = VirtualPath::issue_record(&issue_id);
            let issue: Issue = match image.entry(&issue_path)? {
                RepositoryEntry::File { content, .. } => {
                    crate::repository_state::decode_issue_record(&issue_path, content.bytes())?
                }
                RepositoryEntry::Absent => {
                    return Err(crate::storage::IssueNotFoundError::new(issue_id.clone()).into())
                }
                _ => return Err(anyhow!("captured issue path is not an ordinary file")),
            };
            if issue.id != issue_id {
                return Err(anyhow!(
                    "captured issue identity mismatch: requested {}, found {}",
                    issue_id,
                    issue.id
                ));
            }
            let declarations = crate::repository_state::declarations_from_image(&image)?;
            let warnings = refuse_foreign_leases_held(
                declarations.config().enforcement_mode(),
                std::slice::from_ref(&issue_id),
                claims_guard.as_ref(),
            )?;
            let derived =
                derive_captured_issue_mutation(issue, declarations.gates(), &request, &context)?;
            let plan = finalize(&layout, &image, &context, &derived.intents, None)?;
            Ok(SessionStep::Apply(plan, warnings))
        })
    }

    /// Publish `draft`, whose id `context` derived, as a new issue, with its
    /// advisory local-rule findings, then the graph-rule findings attributed to it.
    fn publish_issue_creation(
        &self,
        context: &crate::repository_state::MutationContext,
        draft: Issue,
        explicit_type: bool,
        force: bool,
    ) -> Result<(Issue, Vec<crate::validation::ReportedFinding>)>
    where
        S: crate::storage::RepositoryStateStore,
    {
        use crate::repository_state::{created_issue, finalize, MutationIntent, VirtualPath};

        let layout = self.require_layout()?;
        with_mutation_session(&self.storage, &layout, "issue creation", |session| {
            let issue_id = draft.id.clone();
            let Some(mut base) = self.capture_mutation_base(
                session,
                &[VirtualPath::ISSUES, VirtualPath::issue_record(&issue_id)],
                &[],
            )?
            else {
                return Ok(SessionStep::Retry);
            };
            let mut issues = std::mem::take(&mut base.issues);
            let image = &base.image;
            let declarations = base.declarations()?;
            let graph = CapturedGraphEvidence::capture(declarations, image, &issues, context)?;
            let mut final_draft = draft.clone();
            // Local rules see the created state, so readiness precedes validation.
            let projected = issues
                .iter()
                .cloned()
                .chain([final_draft.clone()])
                .collect::<Vec<_>>();
            if derive_draft_promotions(&issues, &projected).contains(&issue_id) {
                final_draft.state = State::Ready;
            }
            if label_utils::type_label_value(&final_draft.labels).is_none() {
                if let Some(default_type) = declarations
                    .config()
                    .validation
                    .as_ref()
                    .and_then(|validation| validation.default_type.as_deref())
                {
                    final_draft
                        .labels
                        .push(label_utils::type_label(default_type));
                }
            }
            if explicit_type {
                let repo_format = declarations.config().content_format();
                let evaluation = crate::validation::evaluate_local(
                    &final_draft,
                    declarations.rules(),
                    repo_format,
                )?;
                if let Some(finding) = evaluation
                    .findings()
                    .into_iter()
                    .find(|finding| finding.rule == "type-hierarchy-known")
                {
                    return Err(
                        crate::errors::ValidationFailedError::new(finding.message.clone()).into(),
                    );
                }
            }
            let validation = derive_write_validation(&final_draft, declarations, force)?;
            let intents = std::iter::once(MutationIntent::CreateIssue {
                draft: Box::new(final_draft.clone()),
            })
            .chain(
                validation
                    .bypassed_rules
                    .iter()
                    .map(|rule| MutationIntent::RecordEvent {
                        phase: 9,
                        event: Box::new(EventBody::draft_local_rule_bypassed(
                            issue_id.clone(),
                            rule.clone(),
                        )),
                    }),
            )
            .collect::<Vec<_>>();
            let created = created_issue(&final_draft, context.timestamp());
            issues.push(created.clone());
            let rules = declarations.rules.rules.iter().collect::<Vec<_>>();
            let findings = validation
                .warnings
                .iter()
                .chain(
                    graph
                        .evaluate_graph(
                            &rules,
                            &issues,
                            crate::domain::queries::IssueIndex::new(&issues).view(),
                        )?
                        .iter()
                        .filter(|finding| finding.issue_id.as_ref() == Some(&issue_id))
                        .map(|finding| &finding.finding),
                )
                .map(|finding| {
                    crate::validation::ReportedFinding::new(Some(issue_id.clone()), finding)
                })
                .collect();
            let plan = finalize(&layout, image, context, &intents, None)?;
            Ok(SessionStep::Apply(plan, (created, findings)))
        })
    }

    /// Get reference to the storage backend
    fn storage(&self) -> &S {
        &self.storage
    }

    /// Capture a state change's preflight in its own session, growing it to
    /// the precheck base when `requires_prechecks` holds for the target,
    /// because precheck gates run outside the repository lock. The prechecks
    /// are planned for the issue as `project` leaves it.
    fn capture_state_change_preflight(
        &self,
        layout: &crate::repository_state::RepositoryLayout,
        issue_id: &IssueId,
        requires_prechecks: impl FnOnce(&Issue) -> bool,
        project: impl FnOnce(Issue, &crate::declarations::GateRegistry) -> Result<Issue>,
    ) -> Result<Option<StateChangePreflight>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let mut session = self.storage.open_mutation_session(layout.clone())?;
        let Some(light) =
            self.capture_mutation_preflight(session.as_mut(), issue_id, requires_prechecks)?
        else {
            return Ok(None);
        };
        let target = light.target.id;
        // A preflight without prechecks reads only configuration.
        let Some(base) = light.base else {
            return Ok(Some(StateChangePreflight {
                target,
                enforcement_mode: crate::repository_state::assemble_config(&light.image)?
                    .enforcement_mode(),
                precheck: None,
            }));
        };
        let records = (base.issues, base.values);
        let declarations =
            crate::repository_state::declarations_seeded(&light.image, base.config, base.gates)?;
        let enforcement_mode = declarations.config().enforcement_mode();
        let config = declarations.config;
        let registry = declarations.gates;
        let issue = project(
            records
                .0
                .iter()
                .find(|issue| issue.id == target)
                .cloned()
                .ok_or_else(|| crate::storage::IssueNotFoundError::new(target.clone()))?,
            &registry,
        )?;
        Ok(self
            .capture_precheck_preflights(
                session.as_mut(),
                light.image,
                config,
                vec![issue],
                &registry,
                records,
            )?
            .and_then(|preflights| preflights.into_iter().next())
            .map(|precheck| StateChangePreflight {
                target,
                enforcement_mode,
                precheck: Some(precheck),
            }))
    }

    /// Plan the prechecks of each `planned` issue, growing `image`, a mutation
    /// base read with those issues as precheck targets, to what they read;
    /// `config` is the configuration assembled from `image`, and `records`
    /// its issues with their JSON values, which every later reader shares.
    fn capture_precheck_preflights(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
        image: crate::repository_state::RepositoryImage,
        config: crate::config::JitConfig,
        planned: Vec<Issue>,
        registry: &crate::declarations::GateRegistry,
        records: validate::ParsedRecords,
    ) -> Result<Option<Vec<PrecheckPreflight>>>
    where
        S: crate::storage::RepositoryStateStore,
    {
        // A precheck validating the whole repository runs over the validation
        // base; the base read the stored issues' prompts, not those of gates
        // the change adds.
        let unread_prompts = planned
            .iter()
            .map(|issue| precheck_prompt_paths(image.layout(), issue, registry))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .map(|(_, path)| path)
            .filter(|path| !image.capture_spec().contains_path(path))
            .collect::<Vec<_>>();
        let broad = planned
            .iter()
            .any(|issue| has_broad_precheck(issue, registry));
        let (image, config, records) = match broad || !unread_prompts.is_empty() {
            false => (image, config, records),
            true => match self.capture_proposed_base_decoded(
                session,
                &unread_prompts,
                Some(image),
                Some((Ok(records.0), records.1)),
            )? {
                Some((image, config, (issues, values))) => (image, config?, (issues?, values)),
                None => return Ok(None),
            },
        };
        let validates_repository = planned.iter().any(|issue| {
            precheck_gates(issue, registry).iter().any(|gate| {
                matches!(
                    gate.checker,
                    Some(crate::declarations::GateChecker::RepositoryValidation)
                )
            })
        });
        let mut documents = gate_check::DiscoveredDocuments::default();
        let Some(image) = grow_discovering(session, image, |image, spec| {
            planned.iter().try_for_each(|issue| {
                gate_check::discover_gate_inputs(
                    image,
                    spec,
                    &mut documents,
                    issue,
                    &records.0,
                    &precheck_gates(issue, registry),
                    &config,
                )
            })
        })?
        else {
            return Ok(None);
        };
        let history = validates_repository
            .then(|| validate::RepositoryHistory::read(session))
            .transpose()?;
        let records = crate::validation::DecodedRecords::new(records.0, records.1);
        let issues = std::sync::Arc::new(crate::domain::queries::IndexedIssues::new(
            std::sync::Arc::clone(&records.issues),
        ));
        let repository = std::cell::OnceCell::new();
        let validation = std::sync::Arc::new(
            gate_check::SharedValidation::new(history, Some(records), Some(registry.clone()))
                .with_validation_issues(&documents)
                .with_relocated_checkout(
                    self.require_worktree_paths()?.checkout_git_dir().is_some(),
                ),
        );
        planned
            .into_iter()
            .map(|issue| {
                Ok(PrecheckPreflight {
                    captured: gate_check::captured_gate_evidence_sharing(
                        &image,
                        &issue,
                        &config,
                        &precheck_gates(&issue, registry),
                        documents.of(&image, &issue),
                        &repository,
                    )?,
                    image: image.clone(),
                    config: config.clone(),
                    issues: std::sync::Arc::clone(&issues),
                    validation: std::sync::Arc::clone(&validation),
                    issue,
                    registry: registry.clone(),
                })
            })
            .collect::<Result<Vec<_>>>()
            .map(Some)
    }

    /// Run `precheck`'s gates for `target` unless `cached` already holds their
    /// execution for it, returning how many runs the change will record. The
    /// runs take the gate-run ids `context` derives from index `first_run`.
    fn execute_preflight_prechecks(
        &self,
        cached: &mut Option<CachedPrecheckExecution>,
        target: &IssueId,
        precheck: Option<&PrecheckPreflight>,
        first_run: u64,
        context: &crate::repository_state::MutationContext,
    ) -> Result<usize>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let Some(precheck) = precheck else {
            return Ok(0);
        };
        if !cached
            .as_ref()
            .is_some_and(|cached| &cached.target_id == target)
        {
            *cached = Some(CachedPrecheckExecution {
                target_id: target.clone(),
                evidence: precheck.captured.evidence.clone(),
                execution: self.execute_captured_prechecks(precheck, first_run, context)?,
            });
        }
        Ok(cached
            .as_ref()
            .map_or(0, |cached| cached.execution.runs.len()))
    }

    /// Publish the precheck runs that refused a state change on `issue`, the
    /// captured record the change leaves unchanged, then return the refusal.
    fn publish_precheck_refusal<T>(
        &self,
        session: &mut (dyn crate::storage::RepositoryMutationSession + '_),
        image: &crate::repository_state::RepositoryImage,
        context: &crate::repository_state::MutationContext,
        issue: Issue,
        recorded: RecordedPrechecks,
        cached: &mut Option<CachedPrecheckExecution>,
    ) -> Result<AttemptOutcome<T>> {
        let intents = recorded.recording_on(issue);
        if !intents.is_empty() {
            let plan = crate::repository_state::finalize(
                &self.require_layout()?,
                image,
                context,
                &intents,
                None,
            )?;
            if let AttemptOutcome::Retry = classify_apply(session.apply(&plan), ())? {
                return Ok(AttemptOutcome::Retry);
            }
        }
        Err(take_precheck_refusal(cached))
    }

    fn publish_captured_field_update(
        &self,
        request: CapturedFieldUpdate,
    ) -> Result<CapturedFieldUpdateOutcome>
    where
        S: crate::storage::RepositoryStateStore,
    {
        use crate::repository_state::finalize;

        let layout = self.require_layout()?;
        let context = production_mutation_context();
        let mut cached_precheck = None::<CachedPrecheckExecution>;
        let requires_prechecks = |issue: &Issue| {
            request
                .state
                .is_some_and(|target| state_change_requires_prechecks(issue, target))
        };
        with_mutation_attempts("issue update", || {
            // Only a change that could start work reads a preflight: its
            // prechecks run outside the repository lock.
            let preflight = match request.state == Some(State::InProgress) {
                false => None,
                true => match self.capture_state_change_preflight(
                    &layout,
                    &request.issue_id,
                    requires_prechecks,
                    |issue, registry| {
                        project_field_update(issue, &request, registry, &context)
                            .map(|projected| projected.issue)
                    },
                )? {
                    Some(preflight) => Some(preflight),
                    None => return Ok(AttemptOutcome::Retry),
                },
            };
            let precheck = preflight
                .as_ref()
                .and_then(|preflight| preflight.precheck.as_ref());
            let precheck_run_paths = match (&preflight, precheck) {
                (Some(preflight), Some(precheck)) => {
                    if request.enforce_lease {
                        // Refuse before running prechecks; the held guard repeats this.
                        let preliminary_guard =
                            claims_mutation_guard(self.require_worktree_paths()?)?;
                        refuse_foreign_leases_held(
                            preflight.enforcement_mode,
                            std::slice::from_ref(&preflight.target),
                            preliminary_guard.as_ref(),
                        )?;
                    }
                    let count = self.execute_preflight_prechecks(
                        &mut cached_precheck,
                        &preflight.target,
                        Some(precheck),
                        0,
                        &context,
                    )?;
                    // The publishing base reads the stored issue's prompts;
                    // the planned issue may name more.
                    gate_run_record_paths(&context, &preflight.target, 0..count as u64)
                        .into_iter()
                        .chain(
                            precheck_prompt_paths(&layout, &precheck.issue, &precheck.registry)?
                                .into_iter()
                                .map(|(_, path)| path),
                        )
                        .collect()
                }
                _ => Vec::new(),
            };
            // The claims guard does not depend on the repository, so it is taken
            // before the one session whose image decides target and lease policy.
            let claims_guard = request
                .enforce_lease
                .then(|| claims_mutation_guard(self.require_worktree_paths()?))
                .transpose()?
                .flatten();
            let mut session = self.storage.open_mutation_session(layout.clone())?;
            let Some(base) = self.capture_precheck_mutation_base(
                session.as_mut(),
                &precheck_run_paths,
                match precheck {
                    Some(_) => std::slice::from_ref(&request.issue_id),
                    None => &[],
                },
                precheck
                    .map(|precheck| std::slice::from_ref(&precheck.issue))
                    .unwrap_or_default(),
            )?
            else {
                return Ok(AttemptOutcome::Retry);
            };
            let (image, issues) = (&base.image, &base.issues);
            let target = require_issue_in_capture(issues, &request.issue_id)?;
            let issue = issues
                .iter()
                .find(|issue| issue.id == target)
                .cloned()
                .ok_or_else(|| crate::storage::IssueNotFoundError::new(target.clone()))?;
            if preflight
                .as_ref()
                .is_some_and(|preflight| preflight.target != target)
                || requires_prechecks(&issue) != precheck.is_some()
            {
                return Ok(AttemptOutcome::Retry);
            }
            let graph =
                CapturedGraphEvidence::capture(base.declarations()?, image, issues, &context)?;
            let lease_warnings = if request.enforce_lease {
                refuse_foreign_leases_held(
                    graph.declarations.config().enforcement_mode(),
                    std::slice::from_ref(&target),
                    claims_guard.as_ref(),
                )?
            } else {
                Vec::new()
            };
            let mut effective_request = request.clone();
            effective_request.issue_id = target.clone();
            let projected = project_field_update(
                issue.clone(),
                &effective_request,
                &graph.declarations.gates,
                &context,
            )?;
            let recorded = record_captured_prechecks(
                cached_precheck.as_ref(),
                precheck.map(|precheck| &precheck.captured),
                &gate_check::EvidenceComparison::new(image, base.documents()),
                &projected.issue,
                graph.declarations.config(),
                &graph.declarations.gates,
            )?;
            if recorded.refused {
                return self.publish_precheck_refusal(
                    session.as_mut(),
                    image,
                    &context,
                    issue,
                    recorded,
                    &mut cached_precheck,
                );
            }
            let index = crate::domain::queries::IssueIndex::new(issues.as_slice());
            let mut derived = derive_prechecked_field_update(
                issue,
                projected,
                recorded,
                &effective_request,
                CapturedTransitionEvidence {
                    issues: index.view(),
                    graph: &graph,
                },
            )?;
            let mut lease_warnings = lease_warnings;
            lease_warnings.append(&mut derived.warnings);
            derived.warnings = lease_warnings;
            let issue_result = crate::repository_state::mutated_issue(
                image,
                &target,
                &derived.intents,
                context.timestamp(),
            )?;
            if derived.intents.is_empty() {
                return match derived.error_after_apply {
                    Some(error) => Err(error.with_warnings(derived.warnings).into()),
                    None => Ok(AttemptOutcome::Done(CapturedFieldUpdateOutcome {
                        issue: issue_result,
                        warnings: derived.warnings,
                        local_outcomes: derived.local_outcomes,
                    })),
                };
            }
            let plan = finalize(&layout, image, &context, &derived.intents, None)?;
            if let AttemptOutcome::Retry = classify_apply(session.apply(&plan), ())? {
                return Ok(AttemptOutcome::Retry);
            }
            match derived.error_after_apply {
                Some(error) => Err(error.with_warnings(derived.warnings).into()),
                None => Ok(AttemptOutcome::Done(CapturedFieldUpdateOutcome {
                    issue: issue_result,
                    warnings: derived.warnings,
                    local_outcomes: derived.local_outcomes,
                })),
            }
        })
    }

    fn publish_captured_claim(
        &self,
        issue_id: &IssueId,
        assignee: crate::domain::Assignee,
    ) -> Result<Issue>
    where
        S: crate::storage::RepositoryStateStore,
    {
        self.publish_captured_lifecycle_mutation(CapturedLifecycleMutation::Claim {
            issue_id: issue_id.clone(),
            assignee,
        })
        .map(|outcome| outcome.issue)
    }

    fn publish_captured_release(
        &self,
        issue_id: &IssueId,
        reason: String,
        released_by: crate::domain::Assignee,
    ) -> Result<Issue>
    where
        S: crate::storage::RepositoryStateStore,
    {
        let outcome =
            self.publish_captured_lifecycle_mutation(CapturedLifecycleMutation::Release {
                issue_id: issue_id.clone(),
                reason,
                released_by,
            })?;
        Ok(outcome.issue)
    }

    fn publish_captured_lifecycle_mutation(
        &self,
        request: CapturedLifecycleMutation,
    ) -> Result<CapturedLifecycleOutcome>
    where
        S: crate::storage::RepositoryStateStore,
    {
        use crate::repository_state::{finalize, MutationIntent};

        let layout = self.require_layout()?;
        let context = production_mutation_context();
        let mut cached_precheck = None::<CachedPrecheckExecution>;
        let coordinate_claims = matches!(request, CapturedLifecycleMutation::Claim { .. });
        with_mutation_attempts("lifecycle mutation", || {
            let Some(StateChangePreflight {
                target: expected_target,
                precheck,
                ..
            }) = self.capture_state_change_preflight(
                &layout,
                request.issue_id(),
                |target| lifecycle_requires_prechecks(&request, target),
                |issue, _| Ok(issue),
            )?
            else {
                return Ok(AttemptOutcome::Retry);
            };
            if let (true, Some(_)) = (coordinate_claims, &precheck) {
                // Refuse before running prechecks; the held guard repeats this.
                let preliminary_guard = claims_mutation_guard(self.require_worktree_paths()?)?;
                if let CapturedLifecycleMutation::Claim { assignee, .. } = &request {
                    ensure_claim_available(preliminary_guard.as_ref(), &expected_target, assignee)?;
                }
            }
            let precheck_run_count = self.execute_preflight_prechecks(
                &mut cached_precheck,
                &expected_target,
                precheck.as_ref(),
                0,
                &context,
            )?;
            let precheck_run_paths =
                gate_run_record_paths(&context, &expected_target, 0..precheck_run_count as u64);

            let claims_guard = coordinate_claims
                .then(|| claims_mutation_guard(self.require_worktree_paths()?))
                .transpose()?
                .flatten();

            let mut session = self.storage.open_mutation_session(layout.clone())?;
            let Some(base) = self.capture_precheck_mutation_base(
                session.as_mut(),
                &precheck_run_paths,
                std::slice::from_ref(request.issue_id()),
                precheck
                    .as_ref()
                    .map(|precheck| std::slice::from_ref(&precheck.issue))
                    .unwrap_or_default(),
            )?
            else {
                return Ok(AttemptOutcome::Retry);
            };
            let (image, issues) = (&base.image, &base.issues);
            if require_issue_in_capture(issues, request.issue_id())? != expected_target {
                return Ok(AttemptOutcome::Retry);
            }
            let mut issue = issues
                .iter()
                .find(|issue| issue.id == expected_target)
                .cloned()
                .ok_or_else(|| crate::storage::IssueNotFoundError::new(expected_target.clone()))?;
            let declarations = base.declarations()?;
            if lifecycle_requires_prechecks(&request, &issue) != precheck.is_some() {
                return Ok(AttemptOutcome::Retry);
            }
            if let CapturedLifecycleMutation::Claim { assignee, .. } = &request {
                ensure_claim_available(claims_guard.as_ref(), &expected_target, assignee)?;
            }
            let recorded = record_captured_prechecks(
                cached_precheck.as_ref(),
                precheck.as_ref().map(|precheck| &precheck.captured),
                &gate_check::EvidenceComparison::new(image, base.documents()),
                &issue,
                declarations.config(),
                &declarations.gates,
            )?;
            if recorded.refused {
                return self.publish_precheck_refusal(
                    session.as_mut(),
                    image,
                    &context,
                    issue,
                    recorded,
                    &mut cached_precheck,
                );
            }
            recorded.record_on(&mut issue);
            match &request {
                CapturedLifecycleMutation::Claim { assignee, .. } => {
                    if let Some(existing) = &issue.assignee {
                        if existing != assignee {
                            return Err(anyhow!(
                                "Issue {} is already assigned to {existing}; refusing to claim as \
                                 {assignee} (re-claiming as {existing} succeeds and promotes it to in_progress)",
                                issue.id,
                            ));
                        }
                        if issue.state == State::InProgress {
                            return Ok(AttemptOutcome::Done(CapturedLifecycleOutcome {
                                issue,
                                changed: false,
                            }));
                        }
                    }
                    if issue.state == State::Backlog {
                        let blockers = issue::blocking_dependencies(
                            &issue,
                            &crate::domain::queries::build_issue_map(issues),
                        );
                        if !blockers.is_empty() {
                            return Err(crate::errors::TransitionBlockedError::dependencies(
                                issue.id.clone(),
                                State::InProgress,
                                issue.state,
                                blockers,
                            )
                            .into());
                        }
                    }
                }
                CapturedLifecycleMutation::AutoDone { .. }
                    if !issue.should_auto_transition_to_done() =>
                {
                    return Ok(AttemptOutcome::Done(CapturedLifecycleOutcome {
                        issue,
                        changed: false,
                    }));
                }
                _ => {}
            }
            let prechecks_changed = !recorded.runs.is_empty();
            let graph = CapturedGraphEvidence::capture(declarations, image, issues, &context)?;
            let index = crate::domain::queries::IssueIndex::new(issues.as_slice());
            let evidence = CapturedTransitionEvidence {
                issues: index.view(),
                graph: &graph,
            };
            let (target, gate_error) =
                derive_state_target(&issue, request.requested_state(&issue), &evidence)?;
            let (mut warnings, mut events, mut update, blocked) = if issue.state == target {
                (Vec::new(), Vec::new(), None, None)
            } else {
                match derive_state_transition(issue.clone(), target, false, evidence)? {
                    DerivedStateTransition::Applied {
                        issue,
                        warnings,
                        events,
                        changed,
                    } => (warnings, events, changed.then_some(*issue), None),
                    DerivedStateTransition::GraphBlocked { error, events } => {
                        (Vec::new(), events, None, Some(error))
                    }
                }
            };
            let RecordedPrechecks {
                runs: precheck_runs,
                events: precheck_events,
                ..
            } = recorded;
            events.extend(precheck_events);
            if prechecks_changed && update.is_none() {
                update = Some(issue.clone());
            }
            if blocked.is_none() {
                let record = update.as_mut().unwrap_or(&mut issue);
                match &request {
                    CapturedLifecycleMutation::Claim { assignee, .. } => {
                        if record.assignee.as_ref() != Some(assignee) {
                            record.assignee = Some(assignee.clone());
                            events.push((
                                4,
                                EventBody::draft_issue_claimed(record.id.clone(), assignee.clone()),
                            ));
                            if update.is_none() {
                                update = Some(issue);
                            }
                        }
                    }
                    CapturedLifecycleMutation::Release {
                        reason,
                        released_by,
                        ..
                    } => {
                        if let Some(assignee) = record.assignee.take() {
                            events.push((
                                4,
                                EventBody::draft_issue_released(
                                    record.id.clone(),
                                    assignee,
                                    reason.clone(),
                                    released_by.clone(),
                                ),
                            ));
                            if update.is_none() {
                                update = Some(issue);
                            }
                        }
                    }
                    _ => {}
                }
            }
            let changed = update.is_some();
            let readiness = update
                .as_ref()
                .map(|updated| derive_dependent_readiness(index.view(), updated, &graph))
                .transpose()?;
            let (readiness, readiness_error) = readiness
                .map(|readiness| (readiness.intents, readiness.error_after_apply))
                .unwrap_or_default();
            let blocked = blocked.or(gate_error).or(readiness_error);
            let intents = update
                .into_iter()
                .map(|issue| MutationIntent::UpdateIssue {
                    issue: Box::new(issue),
                })
                .chain(
                    precheck_runs
                        .into_iter()
                        .map(|draft| MutationIntent::RecordGateRun {
                            draft: Box::new(draft),
                        }),
                )
                .chain(
                    events
                        .into_iter()
                        .map(|(phase, event)| MutationIntent::RecordEvent {
                            phase,
                            event: Box::new(event),
                        }),
                )
                .chain(readiness)
                .collect::<Vec<_>>();
            let issue_result = crate::repository_state::mutated_issue(
                image,
                &expected_target,
                &intents,
                context.timestamp(),
            )?;
            if intents.is_empty() {
                return Ok(AttemptOutcome::Done(CapturedLifecycleOutcome {
                    issue: issue_result,
                    changed,
                }));
            }
            let plan = finalize(&layout, image, &context, &intents, None)?;
            if let AttemptOutcome::Retry = classify_apply(session.apply(&plan), ())? {
                return Ok(AttemptOutcome::Retry);
            }
            if let Some(error) = blocked {
                return Err(error.with_warnings(std::mem::take(&mut warnings)).into());
            }
            Ok(AttemptOutcome::Done(CapturedLifecycleOutcome {
                issue: issue_result,
                changed,
            }))
        })
    }
}

// Helper functions for parsing command-line arguments
#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::EventBody;

    #[test]
    fn test_refuse_foreign_leases_strict_refusal_downcasts_to_foreign_lease_error() {
        let leased = crate::test_utils::issue_id(1);
        let holder: crate::domain::Assignee = "agent:holder".parse().unwrap();

        let error = refuse_foreign_leases(
            crate::config::EnforcementMode::Strict,
            std::slice::from_ref(&leased),
            |_| Ok(Some(holder.clone())),
        )
        .unwrap_err();

        let refusal = error
            .downcast_ref::<crate::errors::ForeignLeaseError>()
            .expect("a strict refusal is a ForeignLeaseError");
        assert_eq!(
            refusal
                .leases()
                .iter()
                .map(|lease| (&lease.issue_id, &lease.holder))
                .collect::<Vec<_>>(),
            [(&leased, &holder)]
        );
    }

    /// Every capture of an executor reuses the parse of declaration sources
    /// (configuration, rules, gates) an earlier capture parsed, failed or not,
    /// however many distinct sources it parsed since, and a source no capture
    /// parsed yet parses once. Template application and a declaration read
    /// resolve each captured image's gate registry once.
    #[test]
    fn test_configuration_parse_parses_each_distinct_source_once_across_captures() {
        use crate::declarations::{parses_on_this_thread, ParsedSource};
        let taxonomy = crate::test_taxonomy::test_taxonomy();
        let config = taxonomy.config_fragment();
        let storage = crate::storage::InMemoryStorage::new();
        let executor = test_helpers::memory_executor_declaring(
            storage.clone(),
            test_helpers::MemoryDeclarations {
                config: Some(&config),
                ..Default::default()
            },
        );
        let template: crate::templates::GraphTemplate = toml::from_str(&format!(
            "name = 'child'\napplies_to = ['{0}']\n[[nodes]]\nrole = 'child'\ntype = '{0}'\n",
            taxonomy.default_type,
        ))
        .unwrap();
        fn parses<T>(run: impl FnOnce() -> T) -> (T, [usize; 3]) {
            let count = || {
                [
                    ParsedSource::Configuration,
                    ParsedSource::Rules,
                    ParsedSource::Gates,
                ]
                .map(parses_on_this_thread)
            };
            let before = count();
            let value = run();
            let after = count();
            (
                value,
                [0, 1, 2].map(|source| after[source] - before[source]),
            )
        }
        let create = |executor: &CommandExecutor<crate::storage::InMemoryStorage>| {
            executor.issues().create_issue(
                "Container".into(),
                String::new(),
                crate::domain::Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
        };

        let (container, creation) = parses(|| create(&executor).unwrap().issue.id);
        crate::resolution_counts::reset();
        let (_, application) = parses(|| {
            executor
                .templates()
                .apply_template_with(&template, &container, &Default::default(), false)
                .unwrap()
        });
        let registry_resolutions =
            crate::resolution_counts::per_source(crate::resolution_counts::Resolution::Registry);
        crate::resolution_counts::reset();
        executor.captured_declarations().unwrap();
        let read_resolutions =
            crate::resolution_counts::per_source(crate::resolution_counts::Resolution::Registry);
        // The fix attempt and the report of its result capture one image each.
        let (_, repair) = parses(|| executor.validation().validate_with_fix(false).unwrap());
        crate::test_harness::seed_memory_repository_file(
            &storage,
            ".jit/config.toml",
            &format!("{config}\n# edited\n"),
        );
        let (_, edited) = parses(|| executor.validation().validate_with_fix(false).unwrap());
        let initialized = |path: &crate::repository_state::VirtualPath| match storage
            .repository_state()
            .entries
            .get(path)
        {
            Some(crate::repository_state::RepositoryEntry::File { content, .. }) => {
                String::from_utf8(content.bytes().to_vec()).unwrap()
            }
            entry => panic!("an initialized {path:?}, not {entry:?}"),
        };
        // An edited sibling source reassembles the configuration without
        // parsing the unchanged `config.toml` again.
        let invariants = initialized(&crate::repository_state::VirtualPath::INVARIANTS);
        crate::test_harness::seed_memory_repository_file(
            &storage,
            ".jit/invariants.toml",
            &format!("# edited\n{invariants}"),
        );
        let (_, sibling) = parses(|| create(&executor).unwrap());
        // Five distinct gate documents, each revisited after the others parsed.
        let gates = initialized(&crate::repository_state::VirtualPath::GATES);
        let mut visit = |variant: usize| {
            crate::test_harness::seed_memory_repository_file(
                &storage,
                ".jit/gates.toml",
                &format!("# variant {variant}\n{gates}"),
            );
            parses(|| create(&executor).unwrap()).1
        };
        let first_visits = (0..5).map(&mut visit).collect::<Vec<_>>();
        let revisits = (0..5).map(&mut visit).collect::<Vec<_>>();
        // A failed assembly is reused like a successful one.
        let malformed = test_helpers::memory_executor_declaring(
            crate::storage::InMemoryStorage::new(),
            test_helpers::MemoryDeclarations {
                config: Some("undeclared_key = 1\n"),
                after_initialization: true,
                ..Default::default()
            },
        );
        let (refused, refusal) = parses(|| {
            create(&malformed).unwrap_err();
            create(&malformed)
        });

        // A rules source naming an unsafe schema reference fails the read with
        // the derivation's own error, after deriving its schema requests once.
        let unsafe_source =
            "[[rules]]\nname = 'escape'\n[rules.assert]\njson-schema = 'schemas/../escape.json'\n";
        let unsafe_rules = test_helpers::memory_executor_declaring(
            crate::storage::InMemoryStorage::new(),
            test_helpers::MemoryDeclarations {
                config: Some(&config),
                rules: Some(unsafe_source),
                after_initialization: true,
                ..Default::default()
            },
        );
        let derivations_before = parses_on_this_thread(ParsedSource::SchemaRequests);
        let unsafe_error = unsafe_rules
            .captured_declarations()
            .err()
            .expect("an unsafe schema reference fails the declaration read");
        let derivations = parses_on_this_thread(ParsedSource::SchemaRequests) - derivations_before;

        assert!(refused.is_err());
        assert_eq!(
            derivations, 1,
            "schema requests derived more than once for one rules source"
        );
        assert!(
            matches!(
                unsafe_error.downcast_ref::<crate::repository_state::DeclarationParseError>(),
                Some(crate::repository_state::DeclarationParseError::Rule(_))
            ),
            "{unsafe_error:?}"
        );
        assert_eq!(
            unsafe_error.to_string(),
            crate::declarations::rules::RuleSet::schema_requests(unsafe_source)
                .unwrap_err()
                .to_string()
        );
        assert_eq!(
            [creation, application, repair, edited, sibling, refusal],
            [
                [1, 1, 1],
                [0, 0, 0],
                [0, 0, 0],
                [1, 0, 0],
                [0, 0, 0],
                [1, 1, 0]
            ]
        );
        assert!(
            !registry_resolutions.is_empty() && registry_resolutions.iter().all(|count| *count == 1),
            "template apply resolved a captured image's gate registry more than once: {registry_resolutions:?}"
        );
        assert!(
            !read_resolutions.is_empty() && read_resolutions.iter().all(|count| *count == 1),
            "a declaration read resolved its final image's gate registry more than once: {read_resolutions:?}"
        );
        assert_eq!(first_visits, [[0, 0, 1]; 5]);
        assert_eq!(revisits, [[0, 0, 0]; 5]);
    }

    #[test]
    fn test_claims_mutation_guard_rejects_invalid_root_path_fallback_and_names_source() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("worktree with spaces");
        let paths = crate::test_utils::primary_checkout_paths(&root);
        let error = claims_mutation_guard(&paths).err().unwrap();
        assert!(error.to_string().contains("root path"));
        assert!(error.to_string().contains(root.to_str().unwrap()));
        assert!(error
            .downcast_ref::<crate::domain::identity::InvalidWorktreeIdError>()
            .is_some());
    }

    #[test]
    fn test_derive_state_transition_resolves_containers_outside_firing_slice() {
        use crate::declarations::rules::RuleSet;

        let taxonomy = crate::test_taxonomy::test_taxonomy();
        let container_type = taxonomy.type_at_level(2);
        let breakdown_type = taxonomy.type_at_level(3);
        let leaf_type = taxonomy.type_at_level(4);
        let config: JitConfig = toml::from_str(&taxonomy.config_fragment()).unwrap();
        let rules = RuleSet::parse(
            &format!(r#"[[rules]]
name = "coverage"
when = {{ type = "{breakdown_type}", state = ["in_progress", "done"] }}
severity = "error"
enforce = true
assert = {{ label-coverage = {{ container-from-label = "brackets", marker = "[hard]", id-pattern = "REQ-[0-9]+", child-type-exclude = ["{breakdown_type}"] }} }}
"#),
            None,
            [],
        ).unwrap();
        let declarations = crate::repository_state::CapturedRepositoryDeclarations::from_parts(
            config.clone(),
            crate::config_manager::namespaces_from_config(&config),
            crate::declarations::GateRegistry::default(),
            rules,
        );
        let context = production_mutation_context();
        let graph = CapturedGraphEvidence {
            declarations: &declarations,
            plan_content: std::collections::HashMap::new(),
            context: &context,
        };
        let make = |title: &str, kind: &str| {
            let mut issue = crate::test_utils::fixture_issue(title.into(), String::new());
            issue.labels = vec![format!("type:{kind}")];
            issue
        };
        let mut old_container = make("Old container", container_type);
        let mut old_breakdown = make("Old breakdown", breakdown_type);
        let mut shared_leaf = make("Shared prerequisite", leaf_type);
        let mut new_container = make("New container", container_type);
        let mut target = make("New breakdown", breakdown_type);
        let mut new_leaf = make("New leaf", leaf_type);
        for (container, breakdown, leaf) in [
            (&mut old_container, &mut old_breakdown, &mut shared_leaf),
            (&mut new_container, &mut target, &mut new_leaf),
        ] {
            container.description = "## Success Criteria\n\n- [hard] REQ-01: Covered.".into();
            container.dependencies.push(leaf.id.clone());
            leaf.dependencies.push(breakdown.id.clone());
            breakdown
                .labels
                .push(format!("brackets:{}", container.short_id()));
            leaf.labels
                .push(format!("satisfies:{}/REQ-01", container.short_id()));
        }
        target.dependencies.push(shared_leaf.id.clone());
        old_breakdown.state = State::Done;
        shared_leaf.state = State::Done;
        target.state = State::Ready;
        for state in [State::Done, State::Archived] {
            old_container.state = state;
            old_container.archived_from = (state == State::Archived).then_some(State::Done);
            let issues = vec![
                old_container.clone(),
                old_breakdown.clone(),
                shared_leaf.clone(),
                new_container.clone(),
                target.clone(),
                new_leaf.clone(),
            ];
            let result = derive_state_transition(
                target.clone(),
                State::InProgress,
                false,
                CapturedTransitionEvidence {
                    issues: crate::domain::queries::IssueIndex::new(issues.as_slice()).view(),
                    graph: &graph,
                },
            )
            .unwrap();
            assert!(
                matches!(result, DerivedStateTransition::Applied { .. }),
                "valid container outside firing slice must resolve in state {state:?}"
            );
        }
    }

    #[test]
    fn test_derive_state_transition_preserves_invalid_hierarchy_error() {
        use crate::declarations::rules::{Rule, RuleScope, RuleSet, Selector, Severity};

        let taxonomy = crate::test_taxonomy::test_taxonomy();
        let type_name = taxonomy.type_at_level(4).to_string();
        let mut issue = crate::test_utils::fixture_issue("Transition".into(), String::new());
        issue.labels = vec![format!("type:{type_name}")];

        let config_text = crate::test_taxonomy::invalid_hierarchy_config_fragment();
        let config: JitConfig = toml::from_str(&config_text).unwrap();
        let rules = RuleSet {
            rules: vec![Rule {
                name: "graph-probe".to_string(),
                origin: None,
                description: None,
                when: Selector {
                    type_: Some(type_name),
                    ..Selector::default()
                },
                severity: Severity::Error,
                enforce: false,
                assert: RuleSet::parse(
                    "[[rules]]\nname = \"coverage\"\nassert = { label-coverage = {} }",
                    None,
                    [],
                )
                .unwrap()
                .rules[0]
                    .assert
                    .clone(),
                scope: RuleScope::Graph,
            }],
        };
        let declarations = crate::repository_state::CapturedRepositoryDeclarations::from_parts(
            config.clone(),
            crate::config_manager::namespaces_from_config(&config),
            crate::declarations::GateRegistry::default(),
            rules,
        );
        let issues = [issue.clone()];
        let context = production_mutation_context();
        let graph = CapturedGraphEvidence {
            declarations: &declarations,
            plan_content: std::collections::HashMap::new(),
            context: &context,
        };

        let error = derive_state_transition(
            issue,
            crate::domain::State::InProgress,
            false,
            CapturedTransitionEvidence {
                issues: crate::domain::queries::IssueIndex::new(&issues[..]).view(),
                graph: &graph,
            },
        )
        .err()
        .expect("invalid hierarchy must abort the transition");

        assert_eq!(
            error.downcast_ref::<crate::domain::type_taxonomy::ConfigError>(),
            Some(&crate::domain::type_taxonomy::ConfigError::InvalidLevel(0))
        );
    }

    #[test]
    fn test_production_mutation_context_factory_defaults_to_empty_annotation() {
        assert!(production_mutation_context()
            .dispatch_annotation()
            .is_none());
    }

    /// A dispatch-scoped override fact, as the linked-checkout write guard installs it.
    fn override_annotation() -> crate::repository_state::MutationContextAnnotation {
        crate::repository_state::MutationContextAnnotation::LinkedCheckoutWriteOverridden {
            checkout: std::path::PathBuf::from("/repo/.worktrees/feature"),
            declared_stance: crate::domain::LinkedCheckoutWriteStance::Refuse,
            invocation_override: crate::domain::LinkedCheckoutWriteStance::Allow,
        }
    }

    #[test]
    fn test_dispatch_mutation_annotation_scope_restores_default_after_return_and_unwind() {
        assert!(production_mutation_context()
            .dispatch_annotation()
            .is_none());

        with_dispatch_mutation_annotation(override_annotation(), || {
            assert_eq!(
                production_mutation_context().dispatch_annotation(),
                Some(&override_annotation())
            );
            with_dispatch_mutation_annotation(override_annotation(), || {
                assert!(production_mutation_context()
                    .dispatch_annotation()
                    .is_some());
            });
            assert!(production_mutation_context()
                .dispatch_annotation()
                .is_some());
            std::thread::spawn(|| {
                assert!(production_mutation_context()
                    .dispatch_annotation()
                    .is_none());
            })
            .join()
            .unwrap();
        });
        assert!(production_mutation_context()
            .dispatch_annotation()
            .is_none());

        let unwound = std::panic::catch_unwind(|| {
            with_dispatch_mutation_annotation(override_annotation(), || {
                panic!("scope cleanup probe")
            });
        });
        assert!(unwound.is_err());
        assert!(production_mutation_context()
            .dispatch_annotation()
            .is_none());
    }

    #[test]
    fn test_create_issue_under_dispatch_override_persists_the_audit_record_with_the_issue_events() {
        use crate::domain::{LinkedCheckoutWriteStance, Priority};
        use crate::storage::IssueStore;
        let taxonomy = crate::test_taxonomy::test_taxonomy();
        let storage = crate::storage::InMemoryStorage::new();
        let executor = crate::commands::test_helpers::memory_executor_declaring(
            storage.clone(),
            crate::commands::test_helpers::MemoryDeclarations {
                config: Some(&taxonomy.config_fragment()),
                ..Default::default()
            },
        );
        let events_before = storage
            .read_events()
            .expect("read the event log before the permitted mutation");
        let annotation = override_annotation();
        let expected_checkout = std::path::PathBuf::from("/repo/.worktrees/feature");
        let expected_declared_stance = LinkedCheckoutWriteStance::Refuse;
        let expected_invocation_override = LinkedCheckoutWriteStance::Allow;

        let issue_id = with_dispatch_mutation_annotation(annotation, || {
            executor.issues().create_issue(
                "Permitted mutation".to_string(),
                "Issue created while an override permitted the invocation".to_string(),
                Priority::Normal,
                Vec::new(),
                vec![crate::test_taxonomy::type_label(&taxonomy, 4)],
                None,
                None,
                None,
                false,
            )
        })
        .expect("the permitted mutation succeeds")
        .issue
        .id;

        let events_after = storage
            .read_events()
            .expect("read the event log after the permitted mutation");
        assert!(
            events_after.starts_with(&events_before),
            "the permitted mutation must preserve the prior event-log prefix"
        );
        let appended = &events_after[events_before.len()..];
        let override_records = appended
            .iter()
            .filter(|event| {
                matches!(
                    event.body(),
                    EventBody::LinkedCheckoutWriteOverridden { .. }
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            override_records.len(),
            1,
            "the permitted mutation must append exactly one linked-checkout override audit record"
        );
        let override_event = override_records[0];
        let EventBody::LinkedCheckoutWriteOverridden {
            checkout,
            declared_stance,
            invocation_override,
            ..
        } = override_event.body()
        else {
            unreachable!("the selected event is the linked-checkout override audit record");
        };
        assert_eq!(
            checkout, &expected_checkout,
            "the audit record must name the checkout selected by the dispatch site"
        );
        assert_eq!(
            declared_stance, &expected_declared_stance,
            "the audit record must preserve the declared linked-checkout write stance"
        );
        assert_eq!(
            invocation_override, &expected_invocation_override,
            "the audit record must preserve the invocation stance that permitted the mutation"
        );
        assert!(
            !override_event.id().is_empty(),
            "the finalizer must assign a non-empty identifier to the audit record"
        );

        let issue_created_timestamp = appended
            .iter()
            .find_map(|event| match event.body() {
                EventBody::IssueCreated {
                    issue_id: event_issue_id,
                    ..
                } if event_issue_id == &issue_id => Some(event.timestamp()),
                _ => None,
            })
            .expect("the issue-created event must be in the same append as the audit record");
        assert_eq!(
            override_event.timestamp(),
            issue_created_timestamp,
            "the audit record and issue-created event must share one mutation timestamp"
        );
        assert!(
            matches!(
                appended.last(),
                Some(event) if matches!(event.body(), EventBody::LinkedCheckoutWriteOverridden { .. })
            ),
            "canonical event ordering must place the override audit record last in the append"
        );
        storage
            .load_issue(&issue_id)
            .expect("the mutation explained by the audit record must be durable");
    }

    #[test]
    fn test_layout_context_omitted_from_executor_stays_non_git() {
        let dir = tempfile::tempdir().unwrap();
        let repository = crate::test_harness::git::GitRepository::init(dir.path().join("repo"));
        let data = repository.root().join(".jit");
        let explicit_root = repository.root().join("subdirectory");
        std::fs::create_dir(&explicit_root).unwrap();
        let storage = crate::storage::JsonFileStorage::new(&data);
        let layout = crate::storage::discover_repository_layout(&explicit_root, &data).unwrap();
        for (executor, expected_root) in [
            (CommandExecutor::new(storage.clone()), repository.root()),
            (
                CommandExecutor::new(storage).with_layout(layout).unwrap(),
                explicit_root.as_path(),
            ),
        ] {
            let paths = executor.require_worktree_paths().unwrap();
            assert!(!paths.has_claims_coordination());
            assert!(claims_mutation_guard(paths).unwrap().is_none());
            assert_eq!(paths.worktree_root, expected_root);
            assert_eq!(paths.local_jit, data);
        }
    }

    #[test]
    fn test_with_layout_propagates_storage_root_mismatch() {
        let storage = crate::storage::InMemoryStorage::new();
        let foreign = crate::storage::InMemoryStorage::new().repository_layout();
        assert!(CommandExecutor::new(storage).with_layout(foreign).is_err());
    }

    #[test]
    fn test_repository_layout_normalizes_only_leading_current_directory_components() {
        use crate::repository_state::{RepositoryLayout, RepositoryRootEvidence, VirtualPath};
        let layout = RepositoryLayout::new(
            RepositoryRootEvidence::new("/repo", "worktree", true),
            RepositoryRootEvidence::new("/external/jit-data", "data", true),
        )
        .unwrap();

        assert_eq!(
            layout
                .classify_repository_relative("./contrib/gates/code-review-prompt.md")
                .unwrap(),
            VirtualPath::worktree("contrib/gates/code-review-prompt.md").unwrap()
        );
        assert_eq!(
            layout
                .classify_repository_relative("././.jit/gates.toml")
                .unwrap(),
            VirtualPath::data("gates.toml").unwrap()
        );

        let control = format!("./scripts/{}prompt", '\u{0007}');
        for path in [
            "",
            "./",
            "././",
            ".jit/",
            "./.jit/",
            "../outside",
            "./../outside",
            "/absolute",
            "./scripts/./prompt",
            "./scripts//prompt",
            "./scripts\\prompt",
            "./C:/prompt",
            control.as_str(),
        ] {
            assert!(
                layout.classify_repository_relative(path).is_err(),
                "{path:?}"
            );
        }
        assert!(VirtualPath::worktree("./contrib/gates/code-review-prompt.md").is_err());
    }

    #[test]
    fn test_publish_repository_export_retries_apply_conflict() {
        use crate::repository_state::{CaptureBudget, RepositoryExportIntent, VirtualPath};
        use crate::storage::{InMemoryStorage, IssueStore};

        let storage = InMemoryStorage::new();
        let occupied_issue_path = VirtualPath::issue_record(&crate::test_utils::issue_id(1));
        storage.add_data_file(occupied_issue_path.relative().as_str(), "{}");
        let layout = storage.repository_layout();
        let executor = CommandExecutor::new(storage.clone())
            .with_layout(layout.clone())
            .unwrap();
        storage.inject_repository_state_apply_conflicts(1);
        let intent = RepositoryExportIntent::new_absent_file(
            VirtualPath::data("issues/snapshot.tar").unwrap(),
            b"snapshot".to_vec(),
        );

        executor
            .publish_repository_export(
                &layout,
                &intent,
                CaptureBudget {
                    max_listings: 1,
                    max_bytes: 1024,
                    max_depth: 8,
                },
            )
            .unwrap();
        assert_eq!(
            storage
                .read_repo_file(".jit/issues/snapshot.tar")
                .unwrap()
                .as_deref(),
            Some("snapshot")
        );
    }

    /// Seed a ready issue with one automated and one passed manual precheck gate.
    fn seed_precheck_evidence(storage: &crate::storage::InMemoryStorage) -> IssueId {
        use crate::declarations::{GateChecker, GateDefinition, GateRegistry, GateStage};
        use std::collections::HashMap;

        storage.add_worktree_file("start-prompt.md", "captured prompt");
        let mut registry = GateRegistry::default();
        registry.gates.insert(
            "auto-start".parse().unwrap(),
            GateDefinition {
                version: 1,
                key: "auto-start".parse().unwrap(),
                title: "Auto start".to_string(),
                description: String::new(),
                stage: GateStage::Precheck,
                mode: GateMode::Auto,
                checker: Some(GateChecker::Exec {
                    command: "true".to_string(),
                    timeout_seconds: 10,
                    working_dir: None,
                    env: HashMap::new(),
                    pass_context: true,
                    prompt: None,
                    prompt_file: Some("start-prompt.md".to_string()),
                }),
                priority: 1,
                reserved: HashMap::new(),
                inputs: None,
            },
        );
        registry.gates.insert(
            "manual-start".parse().unwrap(),
            GateDefinition {
                version: 1,
                key: "manual-start".parse().unwrap(),
                title: "Manual start".to_string(),
                description: String::new(),
                stage: GateStage::Precheck,
                mode: GateMode::Manual,
                checker: None,
                priority: 2,
                reserved: HashMap::new(),
                inputs: None,
            },
        );
        crate::commands::test_helpers::seed_gate_registry(storage, &registry);
        let mut issue = crate::test_utils::fixture_issue("checked".to_string(), String::new());
        issue.state = State::Ready;
        issue.gates_required = vec![
            "auto-start".parse().unwrap(),
            "manual-start".parse().unwrap(),
        ];
        issue.gates_status.insert(
            "manual-start".parse().unwrap(),
            GateState {
                status: GateStatus::Passed,
                updated_by: Some("human:reviewer".parse().unwrap()),
                updated_at: chrono::Utc::now(),
                run_id: None,
            },
        );
        let issue_id = issue.id.clone();
        crate::commands::test_helpers::seed_issue(storage, issue);
        issue_id
    }

    fn capture_precheck_evidence(
        executor: &CommandExecutor<crate::storage::InMemoryStorage>,
        issue_id: &IssueId,
    ) -> gate_check::CapturedGateEvidence {
        use crate::storage::RepositoryStateStore;
        let mut session = executor
            .storage
            .open_mutation_session(executor.require_layout().unwrap())
            .unwrap();
        let base = executor
            .capture_mutation_base(session.as_mut(), &[], std::slice::from_ref(issue_id))
            .unwrap()
            .unwrap();
        let issue = base
            .issues
            .iter()
            .find(|issue| &issue.id == issue_id)
            .unwrap();
        let declarations = base.declarations().unwrap();
        let image = grow_discovering(session.as_mut(), base.image.clone(), |image, spec| {
            document::discover_issue_documents(image, spec, issue, declarations.config()).map(drop)
        })
        .unwrap()
        .unwrap();
        captured_precheck_evidence(
            &image,
            issue,
            declarations.config(),
            &declarations.gates,
            None,
        )
        .unwrap()
    }

    fn prior_precheck_run(issue_id: &IssueId) -> crate::domain::GateRunResult {
        crate::domain::GateRunResult {
            schema_version: crate::domain::GATE_RUN_SCHEMA_VERSION,
            run_id: crate::test_utils::gate_run_id(1),
            gate_key: "auto-start".parse().unwrap(),
            stage: crate::declarations::GateStage::Precheck,
            issue_id: issue_id.clone(),
            commit: None,
            branch: None,
            status: crate::domain::GateRunStatus::Passed,
            started_at: chrono::Utc::now(),
            completed_at: Some(chrono::Utc::now()),
            duration_ms: Some(1),
            exit_code: Some(0),
            termination: None,
            stdout: String::new(),
            stderr: String::new(),
            command: "true".to_string(),
            by: None,
            message: None,
            findings: None,
            inputs_digest: None,
            origin: crate::domain::GateVerdictOrigin::Executed,
            evaluation_stability: GateEvaluationStability::Stable,
        }
    }

    fn captured_issue_spec(id: &IssueId) -> crate::repository_state::CaptureSpec {
        use crate::repository_state::{CaptureBudget, CaptureSpec, VirtualPath};
        let paths = std::collections::BTreeSet::from([VirtualPath::issue_record(id)]);
        let mut spec = CaptureSpec::new(
            paths,
            CaptureBudget {
                max_listings: 0,
                max_bytes: 1024 * 1024,
                max_depth: 4,
            },
        )
        .unwrap();
        spec.discover_tail(VirtualPath::EVENTS).unwrap();
        spec
    }

    /// The capture of an issue mutation over `id` whose gate-run records
    /// `context` derives ids for.
    fn captured_gate_issue_spec(
        id: &IssueId,
        context: &crate::repository_state::MutationContext,
    ) -> crate::repository_state::CaptureSpec {
        use crate::repository_state::{CaptureBudget, CaptureSpec, VirtualPath};
        let mut paths = std::collections::BTreeSet::from([
            VirtualPath::issue_record(id),
            VirtualPath::data("gates.toml").unwrap(),
        ]);
        paths.extend(gate_run_record_paths(context, id, 0..1));
        let mut spec = CaptureSpec::new(
            paths,
            CaptureBudget {
                max_listings: 0,
                max_bytes: 1024 * 1024,
                max_depth: 4,
            },
        )
        .unwrap();
        spec.discover_tail(VirtualPath::EVENTS).unwrap();
        spec
    }

    fn issue_from_image(image: &crate::repository_state::RepositoryImage, id: &IssueId) -> Issue {
        let path = crate::repository_state::VirtualPath::issue_record(id);
        serde_json::from_slice(image.file_bytes(&path).unwrap().unwrap()).unwrap()
    }

    fn event_bytes(plan: &crate::repository_state::MaterializationPlan) -> Vec<u8> {
        plan.delta().appended_event_bytes().unwrap().to_vec()
    }

    fn manual_gate_registry(key: &GateKey) -> crate::declarations::GateRegistry {
        use crate::declarations::{GateDefinition, GateMode, GateRegistry, GateStage};
        let definition = GateDefinition {
            version: 1,
            key: key.clone(),
            title: key.to_string(),
            description: String::new(),
            stage: GateStage::Postcheck,
            mode: GateMode::Manual,
            checker: None,
            priority: 100,
            reserved: std::collections::HashMap::new(),
            inputs: None,
        };
        GateRegistry {
            gates: std::collections::HashMap::from([(key.clone(), definition)]),
        }
    }

    fn gate_registry_from_image(
        image: &crate::repository_state::RepositoryImage,
    ) -> crate::declarations::GateRegistry {
        let path = crate::repository_state::VirtualPath::data("gates.toml").unwrap();
        crate::declarations::parse_gate_registry(image.file_bytes(&path).unwrap().unwrap()).unwrap()
    }

    #[test]
    fn test_captured_issue_retry_preserves_unrelated_change() {
        use crate::repository_state::{finalize, MutationContext};
        use crate::storage::{InMemoryStorage, RepositoryStateStore, RepositoryStateStoreError};

        let storage = InMemoryStorage::new();
        let issue = crate::test_utils::fixture_issue(
            "captured-retry-issue".to_string(),
            "Captured retry".to_string(),
        );
        let id = issue.id.clone();
        crate::commands::test_helpers::seed_issue(&storage, issue);
        let layout = storage.repository_layout();
        let request = CapturedIssueMutation::Assign {
            assignee: "agent:retry".parse().unwrap(),
        };
        let context = MutationContext::deterministic(
            [7; 32],
            chrono::DateTime::parse_from_rfc3339("2026-07-20T10:11:12Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
        );

        let mut first_session = storage.open_mutation_session(layout.clone()).unwrap();
        let first_image = first_session.capture(captured_issue_spec(&id)).unwrap();
        let first = derive_captured_issue_mutation(
            issue_from_image(&first_image, &id),
            &crate::declarations::GateRegistry::default(),
            &request,
            &context,
        )
        .unwrap();
        let first_plan = finalize(&layout, &first_image, &context, &first.intents, None).unwrap();

        // Model an unrelated writer between capture and apply. The stale plan
        // conflicts instead of replacing that writer's label.
        let mut concurrent = storage.load_issue(&id).unwrap();
        concurrent.labels.push("owner:concurrent".to_string());
        crate::commands::test_helpers::seed_issue(&storage, concurrent);
        assert!(matches!(
            first_session.apply(&first_plan),
            Err(RepositoryStateStoreError::RetryableConflict { .. })
        ));
        drop(first_session);

        let mut retry_session = storage.open_mutation_session(layout.clone()).unwrap();
        let retry_image = retry_session.capture(captured_issue_spec(&id)).unwrap();
        let retry = derive_captured_issue_mutation(
            issue_from_image(&retry_image, &id),
            &crate::declarations::GateRegistry::default(),
            &request,
            &context,
        )
        .unwrap();
        let retry_plan = finalize(&layout, &retry_image, &context, &retry.intents, None).unwrap();
        retry_session.apply(&retry_plan).unwrap();

        let updated = storage.load_issue(&id).unwrap();
        assert!(updated
            .labels
            .iter()
            .any(|label| label == "owner:concurrent"));
        assert_eq!(updated.assignee.unwrap().to_string(), "agent:retry");
    }

    #[test]
    fn test_captured_issue_idempotent_retry_derives_true_noop() {
        let mut issue = crate::test_utils::fixture_issue(
            "captured-noop-issue".to_string(),
            "Captured no-op".to_string(),
        );
        issue.assignee = Some("agent:same".parse().unwrap());
        let request = CapturedIssueMutation::Assign {
            assignee: "agent:same".parse().unwrap(),
        };
        let derived = derive_captured_issue_mutation(
            issue,
            &crate::declarations::GateRegistry::default(),
            &request,
            &crate::repository_state::MutationContext::preview(),
        )
        .unwrap();
        assert!(
            derived.intents.is_empty(),
            "rebased no-op must write nothing"
        );
        assert!(matches!(
            derived.outcome,
            CapturedIssueMutationOutcome::Unchanged
        ));
    }

    #[test]
    fn test_manual_gate_evidence_repeats_with_fresh_identity_and_time() {
        use crate::repository_state::{finalize, MutationContext};
        use crate::storage::{InMemoryStorage, RepositoryStateStore};

        for status in [GateStatus::Passed, GateStatus::Failed] {
            let storage = InMemoryStorage::new();
            crate::commands::test_helpers::seed_gate_registry(
                &storage,
                &manual_gate_registry(&"review".parse().unwrap()),
            );
            let mut issue = crate::test_utils::fixture_issue(
                format!("repeat-{status:?}"),
                "Repeated evidence".to_string(),
            );
            let id = issue.id.clone();
            let actor: crate::domain::Assignee = "agent:reviewer".parse().unwrap();
            issue.gates_required.push("review".parse().unwrap());
            issue.gates_status.insert(
                "review".parse().unwrap(),
                GateState {
                    status,
                    updated_by: Some(actor.clone()),
                    updated_at: chrono::DateTime::UNIX_EPOCH,
                    run_id: None,
                },
            );
            crate::commands::test_helpers::seed_issue(&storage, issue);
            let layout = storage.repository_layout();
            let request = CapturedIssueMutation::SetManualGateStatus {
                gate_key: "review".parse().unwrap(),
                status,
                by: Some(actor.clone()),
            };
            let first_time = chrono::DateTime::parse_from_rfc3339("2026-07-20T10:00:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc);
            let first_context = MutationContext::deterministic([31; 32], first_time);
            let mut first_session = storage.open_mutation_session(layout.clone()).unwrap();
            let first_image = first_session
                .capture(captured_gate_issue_spec(&id, &first_context))
                .unwrap();
            let first = derive_captured_issue_mutation(
                issue_from_image(&first_image, &id),
                &gate_registry_from_image(&first_image),
                &request,
                &first_context,
            )
            .unwrap();
            let first_plan =
                finalize(&layout, &first_image, &first_context, &first.intents, None).unwrap();
            first_session.apply(&first_plan).unwrap();
            drop(first_session);
            assert_eq!(
                storage.load_issue(&id).unwrap().gates_status[&"review".parse().unwrap()]
                    .updated_at,
                first_time
            );

            let second_time = chrono::DateTime::parse_from_rfc3339("2026-07-20T11:00:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc);
            let second_context = MutationContext::deterministic([32; 32], second_time);
            let mut second_session = storage.open_mutation_session(layout.clone()).unwrap();
            let second_image = second_session
                .capture(captured_gate_issue_spec(&id, &second_context))
                .unwrap();
            let second = derive_captured_issue_mutation(
                issue_from_image(&second_image, &id),
                &gate_registry_from_image(&second_image),
                &request,
                &second_context,
            )
            .unwrap();
            let second_plan = finalize(
                &layout,
                &second_image,
                &second_context,
                &second.intents,
                None,
            )
            .unwrap();
            assert_ne!(event_bytes(&first_plan), event_bytes(&second_plan));
            second_session.apply(&second_plan).unwrap();

            assert_eq!(
                storage.load_issue(&id).unwrap().gates_status[&"review".parse().unwrap()]
                    .updated_at,
                second_time
            );
            let events = storage.read_events().unwrap();
            assert_eq!(events.len(), 2);
            let evidence = events
                .iter()
                .map(|event| match (status, event.body()) {
                    (GateStatus::Passed, EventBody::GatePassed { updated_by, .. })
                    | (GateStatus::Failed, EventBody::GateFailed { updated_by, .. })
                        if updated_by.as_ref() == Some(&actor) =>
                    {
                        (event.id(), event.timestamp())
                    }
                    _ => panic!("unexpected manual gate evidence: {event:?}"),
                })
                .collect::<Vec<_>>();
            assert_eq!(evidence[0].1, first_time);
            assert_eq!(evidence[1].1, second_time);
            assert_ne!(evidence[0].0, evidence[1].0);
            let mut attested_at = storage
                .list_gate_runs_for_issue(&id)
                .unwrap()
                .into_iter()
                .map(|run| run.started_at)
                .collect::<Vec<_>>();
            attested_at.sort();
            assert_eq!(
                attested_at,
                vec![first_time, second_time],
                "each attestation's run carries its own operation's time"
            );
        }
    }

    #[test]
    fn test_manual_gate_pending_status_is_rejected_before_other_validation() {
        let issue = crate::test_utils::fixture_issue(
            "pending-precedence".to_string(),
            "Pending precedence".to_string(),
        );
        let request = CapturedIssueMutation::SetManualGateStatus {
            gate_key: "missing-and-not-required".parse().unwrap(),
            status: GateStatus::Pending,
            by: None,
        };

        let error = match derive_captured_issue_mutation(
            issue,
            &crate::declarations::GateRegistry::default(),
            &request,
            &crate::repository_state::MutationContext::preview(),
        ) {
            Ok(_) => panic!("pending status unexpectedly accepted"),
            Err(error) => error,
        };

        assert_eq!(
            error.to_string(),
            "manual gate status must be passed or failed"
        );
    }

    /// The gate registry is evidence a gate addition reads and never writes, so
    /// a declaration removed after capture is caught by the next session's own
    /// derivation rather than by the first session's publication — the cost
    /// `@/charter/D-17` names.
    #[test]
    fn test_gate_add_retry_rejects_removed_registry_declaration() {
        use crate::repository_state::{finalize, MutationContext};
        use crate::storage::{GateNotFoundError, InMemoryStorage, RepositoryStateStore};

        let storage = InMemoryStorage::new();
        crate::commands::test_helpers::seed_gate_registry(
            &storage,
            &manual_gate_registry(&"review".parse().unwrap()),
        );
        let issue = crate::test_utils::fixture_issue(
            "registry-race".to_string(),
            "Registry race".to_string(),
        );
        let id = issue.id.clone();
        crate::commands::test_helpers::seed_issue(&storage, issue);
        let layout = storage.repository_layout();
        let request = CapturedIssueMutation::AddGates {
            gate_keys: vec!["review".parse().unwrap()],
        };
        let context = MutationContext::deterministic(
            [41; 32],
            chrono::DateTime::parse_from_rfc3339("2026-07-20T12:00:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
        );

        let mut first_session = storage.open_mutation_session(layout.clone()).unwrap();
        let first_image = first_session
            .capture(captured_gate_issue_spec(&id, &context))
            .unwrap();
        let first = derive_captured_issue_mutation(
            issue_from_image(&first_image, &id),
            &gate_registry_from_image(&first_image),
            &request,
            &context,
        )
        .unwrap();
        drop(finalize(&layout, &first_image, &context, &first.intents, None).unwrap());
        drop(first_session);

        crate::commands::test_helpers::seed_gate_registry(
            &storage,
            &crate::declarations::GateRegistry::default(),
        );

        let mut retry_session = storage.open_mutation_session(layout).unwrap();
        let retry_image = retry_session
            .capture(captured_gate_issue_spec(&id, &context))
            .unwrap();
        let error = match derive_captured_issue_mutation(
            issue_from_image(&retry_image, &id),
            &gate_registry_from_image(&retry_image),
            &request,
            &context,
        ) {
            Ok(_) => panic!("retry must revalidate against the changed registry"),
            Err(error) => error,
        };
        assert_eq!(
            error.downcast_ref::<GateNotFoundError>(),
            Some(&GateNotFoundError::Batch(vec!["review".parse().unwrap()]))
        );
        assert!(storage.load_issue(&id).unwrap().gates_required.is_empty());
        assert!(storage.read_events().unwrap().is_empty());
    }

    // Enforcement tests
    #[test]
    fn test_precheck_evidence_detects_manual_status_mutation() {
        use crate::storage::IssueStore;
        let storage = crate::storage::InMemoryStorage::new();
        let issue_id = seed_precheck_evidence(&storage);
        let executor = crate::commands::test_helpers::memory_executor(storage.clone());
        let before = capture_precheck_evidence(&executor, &issue_id).evidence;

        let mut issue = storage.load_issue(&issue_id).unwrap();
        issue
            .gates_status
            .get_mut(&"manual-start".parse().unwrap())
            .unwrap()
            .status = GateStatus::Failed;
        crate::commands::test_helpers::seed_issue(&storage, issue);

        assert_ne!(
            capture_precheck_evidence(&executor, &issue_id).evidence,
            before
        );
    }

    #[test]
    fn test_precheck_evidence_detects_named_run_mutation() {
        let storage = crate::storage::InMemoryStorage::new();
        let issue_id = seed_precheck_evidence(&storage);
        let run = prior_precheck_run(&issue_id);
        let mut issue = storage.load_issue(&issue_id).unwrap();
        issue.gates_status.insert(
            run.gate_key.clone(),
            crate::commands::gate_check::gate_state_from_run(&run),
        );
        crate::commands::test_helpers::seed_issue(&storage, issue);
        let executor = crate::commands::test_helpers::memory_executor(storage.clone());
        let before = capture_precheck_evidence(&executor, &issue_id).evidence;
        storage.add_data_file(
            crate::repository_state::VirtualPath::gate_run_record(&run.issue_id, &run.run_id)
                .relative()
                .as_str(),
            &serde_json::to_string(&run).unwrap(),
        );

        assert_ne!(
            capture_precheck_evidence(&executor, &issue_id).evidence,
            before
        );
    }

    #[test]
    fn test_precheck_evidence_detects_prompt_mutation_and_preserves_captured_bytes() {
        let storage = crate::storage::InMemoryStorage::new();
        let issue_id = seed_precheck_evidence(&storage);
        let executor = crate::commands::test_helpers::memory_executor(storage.clone());
        let before = capture_precheck_evidence(&executor, &issue_id);
        assert_eq!(
            before.prompts[&"auto-start".parse().unwrap()],
            "captured prompt"
        );

        storage.add_worktree_file("start-prompt.md", "mutated prompt");
        let after = capture_precheck_evidence(&executor, &issue_id);

        assert_eq!(
            after.prompts[&"auto-start".parse().unwrap()],
            "mutated prompt"
        );
        assert_ne!(after.evidence, before.evidence);
    }

    #[test]
    fn test_claims_guard_uses_explicit_layout_not_process_cwd() {
        use crate::storage::worktree_paths::WorktreePaths;
        use crate::storage::{ClaimCoordinator, FileLocker};
        use std::time::Duration;

        let repo = tempfile::TempDir::new().unwrap();
        std::fs::create_dir(repo.path().join(".jit")).unwrap();
        crate::test_cli::init_git_repository(repo.path()).unwrap();
        let paths =
            WorktreePaths::detect_for_data_root(&repo.path().join(".jit"), repo.path()).unwrap();
        let coordinator = ClaimCoordinator::new(
            paths.clone(),
            FileLocker::new(Duration::from_secs(1)),
            "wt:test".parse().unwrap(),
            "agent:test".parse().unwrap(),
        );
        coordinator.init().unwrap();
        let issue_id = crate::test_utils::issue_id(0x4000_8000_0000_0000_0001_0f0e_0d0c);
        coordinator
            .acquire_claim_synchronized(
                &issue_id,
                600,
                Some("test lease"),
                crate::storage::claim_coordinator::ClaimAcquireLimits::new(100, 100),
                |_| Ok(()),
            )
            .unwrap();
        let guard = claims_mutation_guard(&paths).unwrap().unwrap();

        let stranger = "agent:stranger".parse().unwrap();
        assert!(guard
            .conflicting_lease(&issue_id, Some(&stranger))
            .unwrap()
            .is_some());
    }
}

#[cfg(test)]
mod mutation_session_contract_tests {
    use super::*;
    use crate::storage::RepositoryStateStoreError;

    fn retryable() -> RepositoryStateStoreError {
        let record =
            crate::repository_state::VirtualPath::issue_record(&crate::test_utils::issue_id(1));
        RepositoryStateStoreError::RetryableConflict {
            path: record.relative().as_str().to_owned(),
        }
    }

    fn non_retryable() -> RepositoryStateStoreError {
        RepositoryStateStoreError::UnsafeTarget("escaping/target".to_string())
    }

    #[test]
    fn test_classify_apply_converges_on_apply_success() {
        let outcome: std::result::Result<(), RepositoryStateStoreError> = Ok(());
        match classify_apply(outcome, 42).unwrap() {
            AttemptOutcome::Done(value) => assert_eq!(value, 42),
            AttemptOutcome::Retry => panic!("a successful apply must converge, not retry"),
        }
    }

    #[test]
    fn test_classify_apply_retries_on_retryable_conflict() {
        let outcome: std::result::Result<(), RepositoryStateStoreError> = Err(retryable());
        assert!(matches!(
            classify_apply(outcome, 42).unwrap(),
            AttemptOutcome::Retry
        ));
    }

    #[test]
    fn test_classify_apply_propagates_non_retryable_error() {
        let outcome: std::result::Result<(), RepositoryStateStoreError> = Err(non_retryable());
        assert!(
            classify_apply(outcome, 42).is_err(),
            "a non-retryable storage error must abort, not fold into a retry"
        );
    }

    #[test]
    fn test_capture_or_retry_returns_image_on_success() {
        use crate::repository_state::{CaptureBudget, CaptureSpec, VirtualPath};
        use crate::storage::{InMemoryStorage, RepositoryStateStore};

        let storage = InMemoryStorage::new();
        storage.add_data_file("config.toml", "");
        let layout = storage.repository_layout();
        let mut session = storage.open_mutation_session(layout).unwrap();
        let budget = CaptureBudget {
            max_listings: 0,
            max_bytes: 1024,
            max_depth: 6,
        };
        let image = session
            .capture(CaptureSpec::new([VirtualPath::data("config.toml").unwrap()], budget).unwrap())
            .unwrap();
        assert!(capture_or_retry(Ok(image)).unwrap().is_some());
    }

    #[test]
    fn test_capture_or_retry_folds_retryable_conflict_into_none() {
        let outcome: std::result::Result<crate::repository_state::RepositoryImage, _> =
            Err(retryable());
        assert!(
            capture_or_retry(outcome).unwrap().is_none(),
            "a retryable capture conflict must signal retry via None"
        );
    }

    #[test]
    fn test_capture_or_retry_propagates_non_retryable_error() {
        let outcome: std::result::Result<crate::repository_state::RepositoryImage, _> =
            Err(non_retryable());
        assert!(capture_or_retry(outcome).is_err());
    }

    #[test]
    fn test_with_mutation_attempts_returns_value_on_first_success() {
        let mut calls = 0usize;
        let value = with_mutation_attempts("first-success", || {
            calls += 1;
            Ok(AttemptOutcome::Done(7))
        })
        .unwrap();
        assert_eq!(value, 7);
        assert_eq!(calls, 1, "a first-attempt success must not retry");
    }

    #[test]
    fn test_with_mutation_attempts_retries_until_convergence() {
        let mut calls = 0usize;
        let value = with_mutation_attempts("eventual-success", || {
            calls += 1;
            if calls < 3 {
                Ok(AttemptOutcome::Retry)
            } else {
                Ok(AttemptOutcome::Done(calls))
            }
        })
        .unwrap();
        assert_eq!(value, 3);
        assert_eq!(calls, 3);
    }

    #[test]
    fn test_with_mutation_attempts_reports_exhaustion_after_retry_limit() {
        let mut calls = 0usize;
        let result: Result<()> = with_mutation_attempts("never-converges", || {
            calls += 1;
            Ok(AttemptOutcome::Retry)
        });
        assert_eq!(
            calls, MUTATION_SESSION_RETRY_LIMIT,
            "the driver must attempt exactly the shared retry bound before giving up"
        );
        let error = result.unwrap_err();
        assert!(
            error.downcast_ref::<MutationSessionExhausted>().is_some(),
            "exhaustion must surface the typed terminal error"
        );
    }

    #[test]
    fn test_with_mutation_attempts_propagates_closure_error_without_retry() {
        let mut calls = 0usize;
        let result: Result<()> = with_mutation_attempts("aborting", || {
            calls += 1;
            Err(anyhow!("fatal"))
        });
        assert!(result.is_err());
        assert_eq!(calls, 1, "a fatal closure error must abort immediately");
    }

    #[test]
    fn test_with_mutation_session_opens_fresh_session_per_attempt_until_done() {
        use crate::storage::InMemoryStorage;

        let storage = InMemoryStorage::new();
        let layout = storage.repository_layout();
        let mut attempts = 0usize;
        let value = with_mutation_session(&storage, &layout, "session-retry", |_session| {
            attempts += 1;
            if attempts < 3 {
                Ok(SessionStep::Retry)
            } else {
                Ok(SessionStep::Done(attempts))
            }
        })
        .unwrap();
        assert_eq!(value, 3);
        assert_eq!(attempts, 3, "each attempt opens one fresh mutation session");
    }

    #[test]
    fn test_with_mutation_session_reports_exhaustion_through_shared_bound() {
        use crate::storage::InMemoryStorage;

        let storage = InMemoryStorage::new();
        let layout = storage.repository_layout();
        let mut attempts = 0usize;
        let result: Result<()> =
            with_mutation_session(&storage, &layout, "session-stuck", |_session| {
                attempts += 1;
                Ok(SessionStep::Retry)
            });
        assert_eq!(
            attempts, MUTATION_SESSION_RETRY_LIMIT,
            "the session path shares the single retry bound"
        );
        assert!(result
            .unwrap_err()
            .downcast_ref::<MutationSessionExhausted>()
            .is_some());
    }
}
