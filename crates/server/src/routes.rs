//! API route definitions

use crate::capture_cache::CaptureCache;
use axum::{
    body::Body,
    extract::{FromRequestParts, OriginalUri, RawQuery, State},
    http::{request::Parts, HeaderValue, Method, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::OnceCell;
use tokio_util::sync::CancellationToken;

use jit::commands::CommandExecutor;
use jit::declarations::GateDefinition;
use jit::domain::identity::{GateKey, GateRunId, IssueId, IssueIdPrefix};
use jit::domain::issue_documents::ListedDocument;
use jit::domain::{Issue, Priority, State as IssueState};
use jit::errors::{InvalidArgumentError, MethodNotAllowedError};
use jit::graph::hierarchy::NodeHierarchy;
use jit::output::failure::classify;
use jit::output::{ErrorCode, GateRunSummary, JsonError};
use jit::search::{SearchOptions, SearchResult};
use jit::storage::{IssueStore, RepositoryStateStore};

use crate::sse;
use crate::watcher::ChangeTracker;

fn status_of(code: ErrorCode) -> StatusCode {
    match code {
        ErrorCode::IssueNotFound
        | ErrorCode::GateNotFound
        | ErrorCode::RepositoryNotFound
        | ErrorCode::DocumentNotFound
        | ErrorCode::ItemNotFound => StatusCode::NOT_FOUND,
        ErrorCode::InvalidArgument
        | ErrorCode::InvalidLabelPattern
        | ErrorCode::AmbiguousId
        | ErrorCode::InvalidIdPrefix
        | ErrorCode::DeletionNotConfirmed => StatusCode::BAD_REQUEST,
        ErrorCode::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
        ErrorCode::CycleDetected
        | ErrorCode::AlreadyExists
        | ErrorCode::Blocked
        | ErrorCode::ProfileConflict
        | ErrorCode::ProfileUncommittedTargets
        | ErrorCode::LinkedCheckoutWriteRefused => StatusCode::CONFLICT,
        ErrorCode::ValidationFailed | ErrorCode::GateFailed => StatusCode::UNPROCESSABLE_ENTITY,
        ErrorCode::PermissionDenied => StatusCode::FORBIDDEN,
        ErrorCode::LockTimeout | ErrorCode::RetryableConflict => StatusCode::SERVICE_UNAVAILABLE,
        ErrorCode::IoError
        | ErrorCode::ParseError
        | ErrorCode::RequiresGit
        | ErrorCode::RepositoryFormatUnsupported
        | ErrorCode::ProfileError
        | ErrorCode::SearchFailed
        | ErrorCode::RipgrepNotFound
        | ErrorCode::GenericError
        | ErrorCode::RecoveryFailed
        | ErrorCode::ServerExited => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

/// A failed request's classification: answered with the status its code maps
/// to and a body serialized as the CLI's `--json` error envelope.
#[derive(Debug)]
struct ApiFailure(JsonError);

impl ApiFailure {
    fn status(&self) -> StatusCode {
        status_of(self.0.error.code)
    }
}

impl IntoResponse for ApiFailure {
    fn into_response(self) -> Response {
        (self.status(), Json(self.0)).into_response()
    }
}

fn reject(error: impl Into<anyhow::Error>) -> ApiFailure {
    let error = error.into();
    let failure = ApiFailure(classify(&error));
    tracing::warn!(status = %failure.status(), "request failed: {error:#}");
    failure
}

/// Run synchronous executor work outside Tokio's async workers.
async fn execute_blocking<S, T>(
    state: &AppState<S>,
    work: impl FnOnce(&CommandExecutor<S>) -> anyhow::Result<T> + Send + 'static,
) -> Result<T, ApiFailure>
where
    S: IssueStore + RepositoryStateStore + Send + Sync + 'static,
    T: Send + 'static,
{
    let executor = Arc::clone(&state.executor);
    tokio::task::spawn_blocking(move || work(&executor))
        .await
        .map_err(reject)?
        .map_err(reject)
}

macro_rules! classified_extractor {
    ($name:ident, $extractor:ident) => {
        struct $name<T>(T);

        #[axum::async_trait]
        impl<T, S> FromRequestParts<S> for $name<T>
        where
            axum::extract::$extractor<T>: FromRequestParts<S>,
            <axum::extract::$extractor<T> as FromRequestParts<S>>::Rejection: std::fmt::Display,
            S: Send + Sync,
        {
            type Rejection = ApiFailure;

            async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiFailure> {
                axum::extract::$extractor::<T>::from_request_parts(parts, state)
                    .await
                    .map(|axum::extract::$extractor(value)| Self(value))
                    .map_err(|rejection| reject(InvalidArgumentError::new(rejection.to_string())))
            }
        }
    };
}

classified_extractor!(Path, Path);
classified_extractor!(Query, Query);

#[derive(Clone)]
pub struct AppState<S: IssueStore + RepositoryStateStore> {
    pub executor: Arc<CommandExecutor<S>>,
    pub tracker: Arc<ChangeTracker>,
    pub capture_cache: Arc<ProjectionCache>,
    pub project_name: String,
    pub shutdown: CancellationToken,
}

impl<S: IssueStore + RepositoryStateStore> AppState<S> {
    /// The state one request is served from: a request is one command, so
    /// its executor parses declarations through a memo of its own.
    fn for_request(&self) -> Self {
        Self {
            executor: Arc::new(self.executor.with_declaration_memo(Arc::default())),
            ..self.clone()
        }
    }
}

struct RequestState<S: IssueStore + RepositoryStateStore>(AppState<S>);

#[axum::async_trait]
impl<S: IssueStore + RepositoryStateStore + Send + Sync> FromRequestParts<AppState<S>>
    for RequestState<S>
{
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        _parts: &mut Parts,
        state: &AppState<S>,
    ) -> Result<Self, Self::Rejection> {
        Ok(Self(state.for_request()))
    }
}

/// Per-version repository capture and its projections.
#[derive(Default)]
pub struct ProjectionCache {
    captures: CaptureCache<Snapshot>,
    /// How many [`CaptureIndex`]es were built, and how many indexed records
    /// reads looked up, so a test can see what a warm read costs.
    #[cfg(test)]
    index_builds: std::sync::atomic::AtomicUsize,
    #[cfg(test)]
    touched: Arc<std::sync::atomic::AtomicUsize>,
}

struct Snapshot {
    issues: Vec<Issue>,
    index: OnceCell<Arc<CaptureIndex>>,
    /// Link facts, rebuilt when a project item source changed since: those
    /// sources live outside the tracker, so the capture's version misses them.
    links: tokio::sync::Mutex<Option<Arc<jit::commands::LinkFacts>>>,
}

/// What a scoped read looks up, built once per capture so a warm read costs
/// the part it selects: the whole graph with a position per id, the hierarchy
/// over owned records with each node's dependents, the open scope, the
/// completion order, and how many issues require each gate.
struct CaptureIndex {
    graph: GraphData,
    position: std::collections::HashMap<IssueId, usize>,
    /// The graph's nodes without their children, which a scope lists anew.
    bare: Vec<GraphNode>,
    /// Each issue's dependencies, for membership tests.
    depends_on: std::collections::HashMap<IssueId, std::collections::HashSet<IssueId>>,
    resolution: jit::graph::hierarchy::HierarchyResolution<Issue>,
    open: std::collections::BTreeSet<IssueId>,
    completions: jit::domain::queries::CompletionOrder,
    days: Vec<DayCount>,
    required: std::collections::HashMap<GateKey, usize>,
    #[cfg(test)]
    touched: Arc<std::sync::atomic::AtomicUsize>,
}

impl CaptureIndex {
    /// The graph node `id` names without its children, counted as one indexed
    /// lookup in tests.
    fn bare_node(&self, id: &IssueId) -> Option<&GraphNode> {
        self.note(1);
        self.position.get(id).map(|&position| &self.bare[position])
    }

    /// Count `n` looked-up or examined entries, in tests.
    fn note(&self, _n: usize) {
        #[cfg(test)]
        self.touched
            .fetch_add(_n, std::sync::atomic::Ordering::Relaxed);
    }

    /// The record `id` names, counted as one indexed lookup in tests.
    fn record(&self, id: &IssueId) -> Option<&Issue> {
        self.note(1);
        self.resolution.node(id)
    }
}

async fn capture_snapshot<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    state: &AppState<S>,
) -> Result<Arc<Snapshot>, ApiFailure> {
    state
        .capture_cache
        .captures
        .get(&state.tracker, || async {
            execute_blocking(state, |executor| {
                let issues = executor.queries().capture_issues()?;
                Ok(Snapshot {
                    issues,
                    index: OnceCell::new(),
                    links: Default::default(),
                })
            })
            .await
        })
        .await
}

pub fn create_routes<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    state: AppState<S>,
) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/issues", get(list_issues))
        .route("/issues/:id", get(get_issue))
        .route("/graph", get(get_graph))
        .route("/completions", get(get_completions))
        .route("/theme.css", get(get_theme))
        .route("/search", get(search_issues))
        .route("/documents", get(get_document_by_path))
        .route("/documents/raw", get(get_document_raw_by_path))
        .route("/raw/*path", get(get_raw_wildcard))
        .route(
            "/issues/:id/documents/:path/content",
            get(get_document_content),
        )
        .route("/issues/:id/documents/:path/raw", get(get_document_raw))
        .route(
            "/issues/:id/documents/:path/history",
            get(get_document_history),
        )
        .route("/gates", get(list_gates))
        .route("/issues/:id/gate-runs", get(list_gate_runs))
        .route("/issues/:id/gate-runs/:run_id", get(get_gate_run))
        .route("/config/hierarchy", get(get_hierarchy))
        .route("/config/namespaces", get(get_namespaces))
        .route("/config/item-kinds", get(get_item_kinds))
        .route("/items", get(list_items))
        .route("/items/search", get(search_items))
        .route("/items/show", get(show_item))
        .route("/resolve", get(resolve_links))
        .route("/events", get(list_events))
        .route("/events/stream", get(events_stream))
        .method_not_allowed_fallback(refuse_method)
        .with_state(state)
}

/// Refuse a method its route does not serve; axum adds the route's `Allow` header.
async fn refuse_method(method: Method, OriginalUri(uri): OriginalUri) -> ApiFailure {
    reject(MethodNotAllowedError::new(method.as_str(), uri.path()))
}

async fn health_check<S: IssueStore + RepositoryStateStore>(
    State(state): State<AppState<S>>,
) -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "service": "jit-api",
        "version": env!("CARGO_PKG_VERSION"),
        "project_name": state.project_name
    }))
}

/// An issue as served by the API: the stored record's fields, plus its
/// `short_id`, with each `dependencies` entry expanded to a [`DependencyRef`]
/// and `documents` holding the issue's document listing, the one `jit doc
/// list` reports.
#[derive(Clone, Debug, Serialize)]
pub struct IssueResponse {
    #[serde(flatten)]
    issue: IssueBody,
    short_id: String,
    dependencies: Vec<DependencyRef>,
    documents: Vec<ListedDocument>,
}

/// A dependency entry: the id and its short id, as `issue show --json` pairs them.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DependencyRef {
    pub id: IssueId,
    pub short_id: String,
}

impl From<&IssueId> for DependencyRef {
    fn from(id: &IssueId) -> Self {
        Self {
            id: id.clone(),
            short_id: id.short_id().to_string(),
        }
    }
}

impl From<Issue> for IssueResponse {
    fn from(issue: Issue) -> Self {
        Self {
            short_id: issue.id.short_id().to_string(),
            dependencies: issue.dependencies.iter().map(DependencyRef::from).collect(),
            documents: issue
                .documents
                .iter()
                .cloned()
                .map(ListedDocument::external)
                .collect(),
            issue: IssueBody(issue),
        }
    }
}

/// An [`Issue`] serialized without its `dependencies` and `documents`, which
/// [`IssueResponse`] serves expanded.
#[derive(Clone, Debug)]
struct IssueBody(Issue);

impl Serialize for IssueBody {
    fn serialize<Ser: serde::Serializer>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error> {
        use serde::ser::Error;
        match serde_json::to_value(&self.0).map_err(Ser::Error::custom)? {
            serde_json::Value::Object(mut fields) => {
                fields.remove("dependencies");
                fields.remove("documents");
                fields.serialize(serializer)
            }
            _ => Err(Ser::Error::custom("issue did not serialize as an object")),
        }
    }
}

#[derive(Default, Deserialize)]
struct IssueListQuery {
    state: Option<IssueState>,
    /// An issue whose containment subtree, itself included, the list holds.
    under: Option<String>,
    /// With `closed_before`: issues first completed in `[closed_after, closed_before)`.
    closed_after: Option<chrono::DateTime<chrono::Utc>>,
    closed_before: Option<chrono::DateTime<chrono::Utc>>,
    /// Keep only [`BRIEF_FIELDS`] of each record and [`BRIEF_NODE_FIELDS`] of
    /// each node, for a reader that lays records out in time.
    #[serde(default)]
    brief: bool,
}

/// The record fields a brief issue list keeps: when work was claimed and done.
const BRIEF_FIELDS: [&str; 3] = ["id", "claimed_at", "done_at"];
/// The node fields a brief issue list keeps: what names a record and places
/// it under its containers.
const BRIEF_NODE_FIELDS: [&str; 6] = ["id", "short_id", "label", "state", "type", "parent"];

/// The `{count, issues}` envelope of an issue list, with the graph nodes of
/// the listed issues and their ancestors, which place each record.
#[derive(Debug, Serialize)]
struct IssueListResponse {
    count: usize,
    issues: Vec<serde_json::Value>,
    nodes: Vec<serde_json::Value>,
}

/// List visible issues, or the explicitly requested state, with documents;
/// `under` narrows the list to a subtree and `closed_after`/`closed_before` to
/// a completion range, each bounded by what it selects.
async fn list_issues<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    RequestState(state): RequestState<S>,
    Query(query): Query<IssueListQuery>,
) -> Result<Json<IssueListResponse>, ApiFailure> {
    let under = match query.under {
        Some(requested) => Some(resolve_issue(&state, requested).await?),
        None => None,
    };
    let snapshot = capture_snapshot(&state).await?;
    let issues: Vec<Issue> = match (under, query.closed_after, query.closed_before) {
        (Some(root), _, _) => {
            // The subtree's own members; their ancestors only place them, in `nodes`.
            capture_index(&state, &snapshot)
                .await?
                .resolution
                .membership_closure(&root)
                .into_iter()
                .cloned()
                .collect()
        }
        (None, Some(after), Some(before)) => capture_index(&state, &snapshot)
            .await?
            .completions
            .within(&snapshot.issues, after, before)
            .into_iter()
            .cloned()
            .collect(),
        (None, None, None) => jit::domain::queries::query_listing(
            &snapshot.issues,
            jit::domain::queries::AllFilter {
                state: query.state,
                ..Default::default()
            },
        ),
        (None, _, _) => {
            return Err(reject(InvalidArgumentError::new(
                "closed_after and closed_before go together".to_string(),
            )))
        }
    };
    let named = ReadScope::Named(issues.iter().map(|issue| issue.id.clone()).collect());
    let placed = scope_ids(&state, &snapshot, &named).await?;
    let nodes = scoped_nodes(&*capture_index(&state, &snapshot).await?, &placed);
    let mut responses: Vec<_> = issues.iter().cloned().map(IssueResponse::from).collect();
    let brief = query.brief;
    execute_blocking(&state, move |executor| {
        let listings = executor.documents().with_issue_documents(issues)?;
        for (response, (_, documents)) in responses.iter_mut().zip(listings) {
            response.documents = documents;
        }
        let keep = |value: &mut serde_json::Value, kept: &[&str]| {
            if let (true, Some(fields)) = (brief, value.as_object_mut()) {
                fields.retain(|key, _| kept.contains(&key.as_str()));
            }
        };
        let issues = responses
            .iter()
            .map(|response| {
                let mut value = serde_json::to_value(response)?;
                keep(&mut value, &BRIEF_FIELDS);
                Ok(value)
            })
            .collect::<Result<Vec<_>, serde_json::Error>>()?;
        let nodes = nodes
            .iter()
            .map(|node| {
                let mut value = serde_json::to_value(node)?;
                keep(&mut value, &BRIEF_NODE_FIELDS);
                Ok(value)
            })
            .collect::<Result<Vec<_>, serde_json::Error>>()?;
        Ok(Json(IssueListResponse {
            count: issues.len(),
            issues,
            nodes,
        }))
    })
    .await
}

/// The repository's theme stylesheet (`[web] theme`), which the UI links after
/// its built-in tokens, so its declarations override them without a rebuild;
/// an empty stylesheet when the repository declares none. Served as CSS with
/// `nosniff`, never cached, so an edit shows on the next load.
async fn get_theme<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    RequestState(state): RequestState<S>,
) -> Result<Response<Body>, ApiFailure> {
    let theme = execute_blocking(&state, |executor| executor.documents().web_theme()).await?;
    let mut response = Response::new(Body::from(theme.unwrap_or_default()));
    let headers = response.headers_mut();
    headers.insert(
        axum::http::header::CONTENT_TYPE,
        HeaderValue::from_static("text/css; charset=utf-8"),
    );
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        axum::http::header::CACHE_CONTROL,
        HeaderValue::from_static("no-cache"),
    );
    Ok(response)
}

/// One UTC day's first completions.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct DayCount {
    day: chrono::NaiveDate,
    count: usize,
}

/// The `{count, days}` envelope of [`get_completions`].
#[derive(Debug, Serialize, Deserialize)]
struct CompletionsResponse {
    count: usize,
    days: Vec<DayCount>,
}

/// First completions per UTC day over the whole history, oldest first: the
/// timeline's range chooser. It grows with the days that saw a completion.
async fn get_completions<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    RequestState(state): RequestState<S>,
) -> Result<Json<CompletionsResponse>, ApiFailure> {
    let snapshot = capture_snapshot(&state).await?;
    let days = capture_index(&state, &snapshot).await?.days.clone();
    Ok(Json(CompletionsResponse {
        count: days.len(),
        days,
    }))
}

fn resolve_issue_path_id<S: IssueStore + RepositoryStateStore>(
    executor: &CommandExecutor<S>,
    requested: &str,
) -> anyhow::Result<IssueId> {
    let prefix = requested.parse::<IssueIdPrefix>()?;
    executor.issues().resolve_issue_id(&prefix)
}

async fn get_issue<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Path(id): Path<String>,
    RequestState(state): RequestState<S>,
) -> Result<Json<IssueResponse>, ApiFailure> {
    execute_blocking(&state, move |executor| {
        let id = resolve_issue_path_id(executor, &id)?;
        let issue = executor.issues().show_issue(&id)?;
        let documents = executor.documents().issue_documents(&issue)?;
        Ok(Json(IssueResponse {
            documents,
            ..IssueResponse::from(issue)
        }))
    })
    .await
}

/// Graph data for visualization: one node per issue, one edge per dependency.
///
/// List envelope: `count` is the number of entries in `nodes`, the primary
/// collection. `edges` is a secondary collection, counted by its own length.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GraphData {
    pub count: usize,
    /// One entry per issue the read selects.
    pub nodes: Vec<GraphNode>,
    /// One entry per dependency edge between selected issues.
    pub edges: Vec<GraphEdge>,
    /// Number of issues in the repository, selected or not.
    pub total: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: IssueId,
    pub short_id: String,
    pub label: String,
    pub state: IssueState,
    pub priority: Priority,
    pub assignee: Option<String>,
    pub labels: Vec<String>,
    pub blocked: bool,
    /// The node's `type:` label value, or `null` when it carries none.
    #[serde(rename = "type")]
    pub type_name: Option<String>,
    /// How many of the node's dependencies are not open work, so a scoped
    /// read that leaves them out can still count them.
    pub closed_dependencies: usize,
    /// DAG-resolved parent, children, cluster, and rank.
    #[serde(flatten)]
    pub hierarchy: NodeHierarchy,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GraphEdge {
    pub from: IssueId,
    pub to: IssueId,
}

/// The capture's [`CaptureIndex`], built on first use.
async fn capture_index<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    state: &AppState<S>,
    snapshot: &Arc<Snapshot>,
) -> Result<Arc<CaptureIndex>, ApiFailure> {
    let index = snapshot
        .index
        .get_or_try_init(|| async {
            #[cfg(test)]
            state
                .capture_cache
                .index_builds
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let issues = snapshot.issues.clone();
            #[cfg(test)]
            let touched = state.capture_cache.touched.clone();
            execute_blocking(state, move |executor| {
                // Build node lookup for blocked state calculation
                let issue_map: std::collections::HashMap<IssueId, &Issue> =
                    issues.iter().map(|i| (i.id.clone(), i)).collect();

                let issue_refs: Vec<&Issue> = issues.iter().collect();
                let config = executor.config().captured_declarations()?.hierarchy()?;
                let resolution = jit::graph::hierarchy::resolve_hierarchy(&issue_refs, &config)?;

                let nodes: Vec<GraphNode> = issues
                    .iter()
                    .map(|issue| GraphNode {
                        id: issue.id.clone(),
                        short_id: issue.id.short_id().to_string(),
                        label: issue.title.clone(),
                        state: issue.state,
                        priority: issue.priority,
                        assignee: issue.assignee.as_ref().map(|a| a.to_string()),
                        labels: issue.labels.clone(),
                        blocked: issue.is_blocked(&issue_map),
                        type_name: jit::labels::type_label_value(&issue.labels).map(str::to_string),
                        closed_dependencies: issue
                            .dependencies
                            .iter()
                            .filter(|dep| issue_map.get(*dep).is_none_or(|d| !d.state.is_open()))
                            .count(),
                        hierarchy: resolution.get(&issue.id).cloned().unwrap_or_default(),
                    })
                    .collect();

                let edges: Vec<GraphEdge> = issues
                    .iter()
                    .flat_map(|issue| {
                        issue.dependencies.iter().map(|dep| GraphEdge {
                            from: issue.id.clone(),
                            to: dep.clone(),
                        })
                    })
                    .collect();

                let facts = resolution
                    .iter()
                    .map(|(id, facts)| (id.clone(), facts.clone()))
                    .collect();
                let graph = GraphData {
                    count: nodes.len(),
                    total: nodes.len(),
                    nodes,
                    edges,
                };
                let position = graph
                    .nodes
                    .iter()
                    .enumerate()
                    .map(|(position, node)| (node.id.clone(), position))
                    .collect();
                let bare = graph
                    .nodes
                    .iter()
                    .map(|node| GraphNode {
                        hierarchy: NodeHierarchy {
                            children: Vec::new(),
                            ..node.hierarchy.clone()
                        },
                        ..node.clone()
                    })
                    .collect();
                let depends_on = issues
                    .iter()
                    .map(|issue| {
                        (
                            issue.id.clone(),
                            issue.dependencies.iter().cloned().collect(),
                        )
                    })
                    .collect();
                let completions = jit::domain::queries::CompletionOrder::new(&issues);
                let days = jit::domain::queries::completions_per_day(&issues)
                    .into_iter()
                    .map(|(day, count)| DayCount { day, count })
                    .collect();
                let required = issues.iter().flat_map(|issue| &issue.gates_required).fold(
                    std::collections::HashMap::new(),
                    |mut required, gate| {
                        *required.entry(gate.clone()).or_default() += 1;
                        required
                    },
                );
                let resolution =
                    jit::graph::hierarchy::HierarchyResolution::from_resolved(issues, facts);
                let open = jit::graph::scope::scope_ids(
                    &resolution,
                    jit::graph::scope::GraphScope::Open,
                    |issue| issue.state.is_open(),
                );
                Ok(Arc::new(CaptureIndex {
                    graph,
                    position,
                    bare,
                    depends_on,
                    resolution,
                    open,
                    completions,
                    days,
                    required,
                    #[cfg(test)]
                    touched,
                }))
            })
            .await
        })
        .await?;
    Ok(index.clone())
}

/// A bounded part of the graph ([`jit::graph::scope::GraphScope`]).
#[derive(Debug, Clone)]
enum ReadScope {
    Open,
    Around(IssueId),
    Under(IssueId),
    Named(Vec<IssueId>),
}

/// The ids `select` picks from the capture's hierarchy.
async fn resolved_ids<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    state: &AppState<S>,
    snapshot: &Arc<Snapshot>,
    select: impl FnOnce(
        &jit::graph::hierarchy::HierarchyResolution<Issue>,
    ) -> std::collections::BTreeSet<IssueId>,
) -> Result<std::collections::BTreeSet<IssueId>, ApiFailure> {
    Ok(select(&capture_index(state, snapshot).await?.resolution))
}

/// The ids `scope` selects from the capture, through the core's scope
/// function; the open scope is kept with the capture.
async fn scope_ids<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    state: &AppState<S>,
    snapshot: &Arc<Snapshot>,
    scope: &ReadScope,
) -> Result<std::collections::BTreeSet<IssueId>, ApiFailure> {
    use jit::graph::scope::GraphScope;
    let core_scope = match scope {
        ReadScope::Open => return Ok(capture_index(state, snapshot).await?.open.clone()),
        ReadScope::Around(id) => GraphScope::Around(id),
        ReadScope::Under(id) => GraphScope::Under(id),
        ReadScope::Named(ids) => GraphScope::Named(ids),
    };
    resolved_ids(state, snapshot, |resolution| {
        jit::graph::scope::scope_ids(resolution, core_scope, |issue| issue.state.is_open())
    })
    .await
}

/// The nodes `ids` selects, each listing only the children selected with it,
/// so a scoped node never carries its container's whole membership. Children
/// come from the selected ids' parents, so the cost is the selection's.
fn scoped_nodes(index: &CaptureIndex, ids: &std::collections::BTreeSet<IssueId>) -> Vec<GraphNode> {
    let mut children: std::collections::HashMap<&IssueId, Vec<IssueId>> =
        std::collections::HashMap::new();
    for id in ids {
        if let Some(parent) = index.resolution.parent(id).filter(|p| ids.contains(*p)) {
            children.entry(parent).or_default().push(id.clone());
        }
    }
    ids.iter()
        .filter_map(|id| index.bare_node(id))
        .map(|node| {
            let mut node = node.clone();
            node.hierarchy.children = children.remove(&node.id).unwrap_or_default();
            node
        })
        .collect()
}

/// The dependency edges between `ids`, each node's found by whichever is
/// smaller, its dependencies or the selection, so the cost is bounded by the
/// selection's size squared.
fn scoped_edges(index: &CaptureIndex, ids: &std::collections::BTreeSet<IssueId>) -> Vec<GraphEdge> {
    ids.iter()
        .filter_map(|id| index.record(id))
        .flat_map(|issue| {
            let deps = &index.depends_on[&issue.id];
            index.note(deps.len().min(ids.len()));
            let targets: Vec<&IssueId> = if deps.len() <= ids.len() {
                issue
                    .dependencies
                    .iter()
                    .filter(|dep| ids.contains(*dep))
                    .collect()
            } else {
                ids.iter().filter(|to| deps.contains(*to)).collect()
            };
            targets.into_iter().map(|to| GraphEdge {
                from: issue.id.clone(),
                to: to.clone(),
            })
        })
        .collect()
}

/// The capture's [`jit::commands::LinkFacts`], built on first use and again
/// whenever the project items they were resolved against changed. Checking
/// reads the project kinds' sources, which do not grow with history.
async fn link_facts<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    state: &AppState<S>,
    snapshot: &Arc<Snapshot>,
) -> Result<Arc<jit::commands::LinkFacts>, ApiFailure> {
    let mut kept = snapshot.links.lock().await;
    let captured = snapshot.clone();
    let current = kept.clone();
    let facts = execute_blocking(state, move |executor| {
        let projects = executor.items().project_addresses()?;
        Ok(match current {
            Some(facts) if facts.resolved_against(&projects) => facts,
            _ => Arc::new(executor.documents().link_facts(&captured.issues)?),
        })
    })
    .await?;
    *kept = Some(facts.clone());
    Ok(facts)
}

/// The issue a path or query names, by id or unique prefix.
async fn resolve_issue<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    state: &AppState<S>,
    requested: String,
) -> Result<IssueId, ApiFailure> {
    execute_blocking(state, move |executor| {
        resolve_issue_path_id(executor, &requested)
    })
    .await
}

/// `scope=open|around|under` with `id` for the last two.
#[derive(Debug, Default, Deserialize)]
struct GraphQuery {
    scope: Option<GraphScopeParam>,
    id: Option<String>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum GraphScopeParam {
    Open,
    Around,
    Under,
}

impl GraphQuery {
    async fn read_scope<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
        self,
        state: &AppState<S>,
    ) -> Result<Option<ReadScope>, ApiFailure> {
        let id = |state, id: Option<String>| async move {
            let requested = id.ok_or_else(|| {
                reject(InvalidArgumentError::new(
                    "this scope needs an issue id".to_string(),
                ))
            })?;
            resolve_issue(state, requested).await
        };
        Ok(match self.scope {
            None => None,
            Some(GraphScopeParam::Open) => Some(ReadScope::Open),
            Some(GraphScopeParam::Around) => Some(ReadScope::Around(id(state, self.id).await?)),
            Some(GraphScopeParam::Under) => Some(ReadScope::Under(id(state, self.id).await?)),
        })
    }
}

/// The graph, or the bounded part a `scope` selects.
///
/// Responds with the [`GraphData`] list envelope: `count` entries in `nodes`,
/// the `edges` between them, and the repository's `total`. Each node carries
/// the canonical hierarchy resolved by the jit library over the whole
/// repository (`jit::graph::hierarchy::resolve_hierarchy`), so a scoped node's
/// placement matches the unscoped one's; a scope also returns every selected
/// node's ancestors, and a node's `children` are those the scope selects.
async fn get_graph<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    RequestState(state): RequestState<S>,
    Query(query): Query<GraphQuery>,
) -> Result<Json<GraphData>, ApiFailure> {
    let scope = query.read_scope(&state).await?;
    let snapshot = capture_snapshot(&state).await?;
    let index = capture_index(&state, &snapshot).await?;
    let Some(scope) = scope else {
        return Ok(Json(index.graph.clone()));
    };
    let ids = scope_ids(&state, &snapshot, &scope).await?;
    let nodes = scoped_nodes(&index, &ids);
    Ok(Json(GraphData {
        count: nodes.len(),
        nodes,
        edges: scoped_edges(&index, &ids),
        total: index.graph.total,
    }))
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    q: String,
    /// Maximum number of results (default: 50)
    #[serde(default = "default_limit")]
    limit: usize,
    #[serde(default)]
    case_sensitive: bool,
    #[serde(default)]
    regex: bool,
}

fn default_limit() -> usize {
    50
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResponse {
    pub query: String,
    pub total: usize,
    pub results: Vec<SearchResult>,
    pub duration_ms: u128,
}

async fn search_issues<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Query(params): Query<SearchQuery>,
    RequestState(state): RequestState<S>,
) -> Result<Json<SearchResponse>, ApiFailure> {
    execute_blocking(&state, move |executor| {
        let start = std::time::Instant::now();

        let semantic = executor.queries().search_issue_matches(
            &params.q,
            jit::commands::SemanticSearchOptions {
                case_sensitive: params.case_sensitive,
                regex: params.regex,
            },
        )?;
        let data_root = match executor
            .config()
            .repository_layout()?
            .data_root()
            .canonicalize()
        {
            Ok(root) => Some(root),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        // Each owned document and each worktree reference outside the data
        // root, grouped by the root its file lies in, keyed by that file's
        // root-relative path with its logical path beside it.
        let mut by_root = std::collections::BTreeMap::<
            std::path::PathBuf,
            std::collections::BTreeMap<String, String>,
        >::new();
        for path in executor.documents().get_issue_document_paths()? {
            let Ok(location) = executor.documents().locate_document(&path) else {
                continue;
            };
            let searchable = location.identity.is_in_data_documents()
                || (location.identity.root_class()
                    == jit::repository_state::RepositoryRootClass::Worktree
                    && !location
                        .file
                        .canonicalize()
                        .ok()
                        .zip(data_root.as_ref())
                        .is_some_and(|(resolved, root)| resolved.starts_with(root)));
            if searchable {
                by_root.entry(location.root).or_default().insert(
                    location
                        .identity
                        .relative()
                        .as_path()
                        .to_string_lossy()
                        .into_owned(),
                    path,
                );
            }
        }
        let options = SearchOptions {
            case_sensitive: params.case_sensitive,
            regex: params.regex,
            max_results: Some(params.limit),
        };
        let mut results = Vec::new();
        for (root, files) in by_root.iter().filter(|_| params.limit > 0) {
            let relative = files.keys().cloned().collect::<Vec<_>>();
            results.extend(
                jit::search::search_files(root, &params.q, options.clone(), &relative)?
                    .into_iter()
                    .map(|result| SearchResult {
                        path: files.get(&result.path).cloned().unwrap_or(result.path),
                        ..result
                    }),
            );
        }
        results.truncate(params.limit);
        for result in &mut results {
            result.issue_id = None;
        }
        results.extend(
            semantic
                .into_iter()
                .take(params.limit.saturating_sub(results.len()))
                .map(|item| SearchResult {
                    // Semantic matches have no source line or byte offsets.
                    path: format!("issues/{}.json", item.issue.id),
                    issue_id: Some(item.issue.id),
                    line_number: 0,
                    line_text: item.text,
                    matches: Vec::new(),
                }),
        );

        let duration_ms = start.elapsed().as_millis();

        Ok(Json(SearchResponse {
            query: params.q,
            total: results.len(),
            results,
            duration_ms,
        }))
    })
    .await
}

#[derive(Debug, Deserialize)]
struct DocumentByPathQuery {
    path: String,
    commit: Option<String>,
}

/// This endpoint allows accessing documents directly by their filesystem path,
/// which is useful for opening documents from search results that may not be
/// associated with a specific issue context.
async fn get_document_by_path<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Query(query): Query<DocumentByPathQuery>,
    RequestState(state): RequestState<S>,
) -> Result<Json<DocumentContentResponse>, ApiFailure> {
    execute_blocking(&state, move |executor| {
        let (bytes, commit_hash) = executor
            .documents()
            .read_path_bytes(&query.path, query.commit.as_deref())?;
        let content = String::from_utf8_lossy(&bytes).into_owned();
        Ok(Json(DocumentContentResponse {
            path: query.path.clone(),
            commit: commit_hash,
            content,
            content_type: infer_content_type(&query.path),
        }))
    })
    .await
}

/// `.jsonl` maps to `application/jsonl`, the type JSON Lines documents for
/// itself, because `mime_guess` knows no type for it.
pub(crate) fn infer_content_type(path: &str) -> String {
    let is_jsonl = std::path::Path::new(path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("jsonl"));
    if is_jsonl {
        "application/jsonl".to_string()
    } else {
        mime_guess::from_path(path)
            .first_or_octet_stream()
            .essence_str()
            .to_string()
    }
}

const PATH_SEGMENT_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Encode one URL path segment, including any slash in the input.
fn percent_encode_segment(segment: &str) -> String {
    utf8_percent_encode(segment, PATH_SEGMENT_ENCODE_SET).to_string()
}

/// Compute the `/api/raw/<parent-dir>/` base href for an HTML file at `html_path`.
fn compute_base_href(html_path: &str) -> String {
    let parent = match html_path.rfind('/') {
        Some(idx) => &html_path[..idx],
        None => "",
    };

    if parent.is_empty() {
        "/api/raw/".to_string()
    } else {
        let encoded: String = parent
            .split('/')
            .map(percent_encode_segment)
            .collect::<Vec<_>>()
            .join("/");
        format!("/api/raw/{encoded}/")
    }
}

/// Check whether a `<base` HTML element is present in a string, ignoring
/// occurrences that appear inside `<script>`, `<style>`, or `<!--` comment
/// blocks (plain string scan — no HTML parser dependency).
fn html_has_base_element(head_content: &str) -> bool {
    let lower = head_content.to_lowercase();
    let len = lower.len();
    let mut pos = 0;
    while pos < len {
        if lower[pos..].starts_with("<!--") {
            if let Some(end) = lower[pos + 4..].find("-->") {
                pos += 4 + end + 3;
                continue;
            } else {
                break;
            }
        }
        if lower[pos..].starts_with("<script") {
            if let Some(end) = lower[pos..].find("</script") {
                pos += end + 9;
                continue;
            } else {
                break;
            }
        }
        if lower[pos..].starts_with("<style") {
            if let Some(end) = lower[pos..].find("</style") {
                pos += end + 8;
                continue;
            } else {
                break;
            }
        }
        if lower[pos..].starts_with("<base ") || lower[pos..].starts_with("<base>") {
            return true;
        }
        // Advance by one UTF-8 char, not one byte — slicing `lower[pos..]`
        // panics if `pos` falls inside a multi-byte character (e.g. non-ASCII
        // text in a <title>).
        pos += lower[pos..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

/// Inserts right after the opening `<head>` (or `<head …attrs…>`) tag.
/// Falls back to inserting after the opening `<html>` tag if there is no
/// `<head>`. Returns the string unchanged if:
/// - It already contains a real `<base>` element inside `<head>` (user intent wins).
/// - There is neither a `<head>` nor an `<html>` element (defensive — don't
///   corrupt non-HTML content that was accidentally routed here).
fn inject_base_href(html: &str, base_href: &str) -> String {
    let lower = html.to_lowercase();

    let head_open_start = lower.find("<head");
    if let Some(start) = head_open_start {
        if let Some(rel_end) = lower[start..].find('>') {
            let tag_end = start + rel_end + 1;

            let head_content = if let Some(hc) = lower.find("</head") {
                &html[..hc]
            } else {
                html
            };

            if html_has_base_element(head_content) {
                return html.to_string();
            }

            let tag = format!("<base href=\"{base_href}\">");
            let mut result = String::with_capacity(html.len() + tag.len());
            result.push_str(&html[..tag_end]);
            result.push_str(&tag);
            result.push_str(&html[tag_end..]);
            return result;
        }
    }

    let html_open_start = lower.find("<html");
    if let Some(start) = html_open_start {
        if let Some(rel_end) = lower[start..].find('>') {
            let tag_end = start + rel_end + 1;
            let tag = format!("<base href=\"{base_href}\">");
            let mut result = String::with_capacity(html.len() + tag.len());
            result.push_str(&html[..tag_end]);
            result.push_str(&tag);
            result.push_str(&html[tag_end..]);
            return result;
        }
    }

    html.to_string()
}

// Defense-in-depth policy for raw document responses. Permits same-origin,
// HTTPS, and data: URLs for scripts/styles/images/fonts — enough for typical
// user-authored HTML (reveal.js decks loading from jsdelivr, inline
// initialization scripts) while blocking plain http:// resources and
// restricting the origin otherwise.
const CSP_HEADER: &str = "default-src 'self' https: data:; script-src 'self' 'unsafe-inline' https:; style-src 'self' 'unsafe-inline' https:; img-src 'self' data: https:;";

// The raw HTML policy adds the sandbox the UI's document iframe applies, so a
// document opened in its own tab also runs in an opaque origin, never the
// API's: its scripts run but cannot read the API with the viewer's origin.
const HTML_CSP_HEADER: &str = "default-src 'self' https: data:; script-src 'self' 'unsafe-inline' https:; style-src 'self' 'unsafe-inline' https:; img-src 'self' data: https:; sandbox allow-scripts allow-popups;";

/// Query parameters for document content
#[derive(Debug, Deserialize)]
struct DocumentContentQuery {
    commit: Option<String>,
}

#[derive(Debug, Serialize)]
struct DocumentContentResponse {
    path: String,
    commit: String,
    content: String,
    content_type: String,
}

async fn get_document_content<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Path((id, path)): Path<(String, String)>,
    Query(query): Query<DocumentContentQuery>,
    RequestState(state): RequestState<S>,
) -> Result<Json<DocumentContentResponse>, ApiFailure> {
    let reading = execute_blocking(&state, {
        let path = path.clone();
        move |executor| {
            let id = resolve_issue_path_id(executor, &id)?;
            executor
                .documents()
                .document_content(&id, &path, query.commit.as_deref())
        }
    })
    .await?;

    Ok(Json(DocumentContentResponse {
        path: path.clone(),
        content: reading.text(),
        commit: reading.commit,
        content_type: infer_content_type(&path),
    }))
}

/// Binary artifacts are served faithfully; HTML responses get a `<base href>`
/// injected so sibling assets resolve via `/api/raw/*path`.
fn raw_document_response(path: &str, bytes: Vec<u8>) -> Response<Body> {
    let content_type = infer_content_type(path);
    let body = if content_type == "text/html" {
        inject_base_href(&String::from_utf8_lossy(&bytes), &compute_base_href(path)).into_bytes()
    } else {
        bytes
    };

    let mut response = Response::new(Body::from(body));
    response.headers_mut().insert(
        axum::http::header::CONTENT_TYPE,
        HeaderValue::from_str(&content_type)
            .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")),
    );
    let policy = if content_type == "text/html" {
        HTML_CSP_HEADER
    } else {
        CSP_HEADER
    };
    response
        .headers_mut()
        .insert("content-security-policy", HeaderValue::from_static(policy));
    response
}

async fn get_document_raw<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Path((id, path)): Path<(String, String)>,
    Query(query): Query<DocumentContentQuery>,
    RequestState(state): RequestState<S>,
) -> Result<Response<Body>, ApiFailure> {
    let reading = execute_blocking(&state, {
        let path = path.clone();
        move |executor| {
            let id = resolve_issue_path_id(executor, &id)?;
            executor
                .documents()
                .document_content(&id, &path, query.commit.as_deref())
        }
    })
    .await?;

    Ok(raw_document_response(&path, reading.bytes))
}

async fn get_document_raw_by_path<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Query(query): Query<DocumentByPathQuery>,
    RequestState(state): RequestState<S>,
) -> Result<Response<Body>, ApiFailure> {
    let (bytes, _commit_hash) = execute_blocking(&state, {
        let path = query.path.clone();
        move |executor| {
            Ok(executor
                .documents()
                .read_path_bytes(&path, query.commit.as_deref())?)
        }
    })
    .await?;
    Ok(raw_document_response(&query.path, bytes))
}

/// Serves arbitrary files from the repository working tree or a pinned git
/// commit.
async fn get_raw_wildcard<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Path(path): Path<String>,
    Query(query): Query<DocumentContentQuery>,
    RequestState(state): RequestState<S>,
) -> Result<Response<Body>, ApiFailure> {
    let (bytes, _commit_hash) = execute_blocking(&state, {
        let path = path.clone();
        move |executor| {
            Ok(executor
                .documents()
                .read_path_bytes(&path, query.commit.as_deref())?)
        }
    })
    .await?;

    Ok(raw_document_response(&path, bytes))
}

#[derive(Debug, Serialize)]
struct DocumentHistoryResponse {
    path: String,
    commits: Vec<CommitInfoResponse>,
}

#[derive(Debug, Serialize)]
struct CommitInfoResponse {
    commit: String,
    author: String,
    date: String,
    message: String,
}

async fn get_document_history<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Path((id, path)): Path<(String, String)>,
    RequestState(state): RequestState<S>,
) -> Result<Json<DocumentHistoryResponse>, ApiFailure> {
    let commits = execute_blocking(&state, {
        let path = path.clone();
        move |executor| {
            let id = resolve_issue_path_id(executor, &id)?;
            Ok(executor.documents().document_history(&id, &path)?.commits)
        }
    })
    .await?;

    let commits_response = commits
        .into_iter()
        .map(|c| CommitInfoResponse {
            commit: c.sha,
            author: c.author,
            date: c.date,
            message: c.message,
        })
        .collect();

    Ok(Json(DocumentHistoryResponse {
        path: path.clone(),
        commits: commits_response,
    }))
}

async fn list_gates<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    RequestState(state): RequestState<S>,
) -> Result<Json<Vec<GateDefinition>>, ApiFailure> {
    execute_blocking(&state, |executor| Ok(Json(executor.gates().list_gates()?))).await
}

#[derive(Debug, Deserialize)]
struct GateRunsQuery {
    gate_key: Option<String>,
}

async fn list_gate_runs<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Path(id): Path<String>,
    Query(params): Query<GateRunsQuery>,
    RequestState(state): RequestState<S>,
) -> Result<Json<Vec<GateRunSummary>>, ApiFailure> {
    let runs = execute_blocking(&state, move |executor| {
        let id = resolve_issue_path_id(executor, &id)?;
        let gate_key = params
            .gate_key
            .map(|key| key.parse::<GateKey>())
            .transpose()?;
        executor.gates().list_gate_runs(&id, gate_key.as_ref())
    })
    .await?;
    Ok(Json(runs.iter().map(GateRunSummary::lean).collect()))
}

async fn get_gate_run<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Path((id, run_id)): Path<(String, String)>,
    RequestState(state): RequestState<S>,
) -> Result<Json<GateRunSummary>, ApiFailure> {
    execute_blocking(&state, move |executor| {
        let id = resolve_issue_path_id(executor, &id)?;
        let run_id = run_id.parse::<GateRunId>()?;
        let run = executor.gates().get_gate_run_result(&id, &run_id)?;
        Ok(Json(GateRunSummary::full(&run)))
    })
    .await
}

#[derive(Debug, Serialize, Deserialize)]
struct HierarchyResponse {
    types: std::collections::HashMap<String, u8>,
    strategic_types: Vec<String>,
    icons: std::collections::HashMap<String, String>,
}

async fn get_hierarchy<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    RequestState(state): RequestState<S>,
) -> Result<Json<HierarchyResponse>, ApiFailure> {
    let (namespaces, icons) = execute_blocking(&state, |executor| {
        let declarations = executor.config().captured_declarations()?;
        let icons = jit::type_icons::hierarchy_icons(declarations.config());
        Ok((declarations.namespaces().clone(), icons))
    })
    .await?;

    let types = namespaces.type_hierarchy.unwrap_or_default();
    let strategic_types = namespaces.strategic_types.unwrap_or_default();

    Ok(Json(HierarchyResponse {
        types,
        strategic_types,
        icons,
    }))
}

#[derive(Debug, Serialize, Deserialize)]
struct NamespacesResponse {
    namespaces: std::collections::HashMap<String, NamespaceInfo>,
}

#[derive(Debug, Serialize, Deserialize)]
struct NamespaceInfo {
    description: String,
    unique: bool,
}

async fn get_namespaces<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    RequestState(state): RequestState<S>,
) -> Result<Json<NamespacesResponse>, ApiFailure> {
    let label_namespaces = execute_blocking(&state, |executor| {
        Ok(executor
            .config()
            .captured_declarations()?
            .namespaces()
            .clone())
    })
    .await?;

    let namespaces = label_namespaces
        .namespaces
        .into_iter()
        .map(|(name, ns)| {
            (
                name,
                NamespaceInfo {
                    description: ns.description,
                    unique: ns.unique,
                },
            )
        })
        .collect();

    Ok(Json(NamespacesResponse { namespaces }))
}

/// An item kind as `[item_kinds]` declares it, for a viewer that tabs, scopes,
/// and links items by kind.
#[derive(Debug, Serialize, Deserialize)]
struct ItemKindInfo {
    name: String,
    aliases: Vec<String>,
    scope: jit::domain::item::KindScope,
    source_of_truth: jit::config::SourceOfTruth,
    /// The markdown source or TOML registry a project kind reads; `None` for an
    /// issue kind.
    source: Option<String>,
    link_namespaces: Vec<String>,
}

/// The `{count, item_kinds}` envelope of the declared item kinds.
#[derive(Debug, Serialize, Deserialize)]
struct ItemKindsResponse {
    count: usize,
    item_kinds: Vec<ItemKindInfo>,
}

/// The declared item kinds, in name order.
async fn get_item_kinds<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    RequestState(state): RequestState<S>,
) -> Result<Json<ItemKindsResponse>, ApiFailure> {
    execute_blocking(&state, |executor| {
        let item_kinds: Vec<ItemKindInfo> = executor
            .items()
            .kinds()?
            .iter()
            .map(|kind| ItemKindInfo {
                name: kind.name().to_string(),
                aliases: kind.aliases().to_vec(),
                scope: kind.kind_scope(),
                source_of_truth: kind.source_of_truth(),
                source: kind
                    .source()
                    .or_else(|| kind.toml_source().map(|d| d.toml.as_str()))
                    .map(str::to_string),
                link_namespaces: kind.link_namespaces().to_vec(),
            })
            .collect();
        Ok(Json(ItemKindsResponse {
            count: item_kinds.len(),
            item_kinds,
        }))
    })
    .await
}

/// Query parameters of the item list and search.
#[derive(Debug, Deserialize)]
struct ItemQuery {
    /// Text matched against self-id, text, and qualified id; empty matches all.
    #[serde(default)]
    q: String,
    /// A kind name or alias.
    kind: Option<String>,
    /// An issue id or prefix: only the items that issue declares.
    issue: Option<String>,
}

/// Every addressable item, optionally of one kind, as `jit item list --json`;
/// with `issue`, the items that issue declares, read from its record alone.
async fn list_items<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Query(params): Query<ItemQuery>,
    RequestState(state): RequestState<S>,
) -> Result<Json<jit::commands::ItemListResult>, ApiFailure> {
    let issue = match params.issue {
        Some(requested) => Some(resolve_issue(&state, requested).await?),
        None => None,
    };
    execute_blocking(&state, move |executor| {
        Ok(Json(match issue {
            Some(id) => executor.items().items_declared_by(&id)?,
            None => executor.items().list_items(params.kind.as_deref())?,
        }))
    })
    .await
}

/// Items matching `q`, as `jit item search --json`.
async fn search_items<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Query(params): Query<ItemQuery>,
    RequestState(state): RequestState<S>,
) -> Result<Json<jit::commands::ItemListResult>, ApiFailure> {
    execute_blocking(&state, move |executor| {
        Ok(Json(
            executor
                .items()
                .search_items(&params.q, params.kind.as_deref())?,
        ))
    })
    .await
}

/// Query parameter of the item show: an address in any form `jit item show` accepts.
#[derive(Debug, Deserialize)]
struct ItemAddressQuery {
    id: String,
}

/// The item an address resolves to, as `jit item show --json`.
async fn show_item<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Query(params): Query<ItemAddressQuery>,
    RequestState(state): RequestState<S>,
) -> Result<Json<ItemPage>, ApiFailure> {
    let snapshot = capture_snapshot(&state).await?;
    let facts = link_facts(&state, &snapshot).await?;
    let captured = snapshot.clone();
    let (shown, linking, gate) = execute_blocking(&state, move |executor| {
        let shown = executor.items().show_item(&params.id)?;
        let links = executor
            .documents()
            .link_context_with(&captured.issues, std::borrow::Cow::Borrowed(&facts))?;
        let linking: Vec<(IssueId, Vec<String>)> = links
            .linking(&shown.item.kind, &shown.item.qualified_id)
            .into_iter()
            .map(|(issue, via)| (issue.id.clone(), via))
            .collect();
        let gates_registry = jit::repository_state::VirtualPath::GATES.repository_relative();
        let reads_gates = executor
            .items()
            .kinds()?
            .iter()
            .find(|kind| kind.name() == shown.item.kind)
            .and_then(|kind| kind.toml_source())
            .is_some_and(|source| source.toml == gates_registry);
        let gate = if reads_gates {
            executor
                .gates()
                .list_gates()?
                .into_iter()
                .find(|gate| gate.key.as_str() == shown.item.self_id)
        } else {
            None
        };
        Ok((shown, linking, gate))
    })
    .await?;
    let index = capture_index(&state, &snapshot).await?;
    let linked_from = linking
        .into_iter()
        .filter_map(|(id, via)| {
            // Without its children: a linking container's members are not part of the page.
            index.bare_node(&id).map(|node| LinkingIssue {
                node: node.clone(),
                via,
            })
        })
        .collect();
    let required_by = gate
        .as_ref()
        .map(|gate| index.required.get(&gate.key).copied().unwrap_or(0));
    Ok(Json(ItemPage {
        issue_short_id: shown
            .issue_full_id
            .as_ref()
            .map(|id| id.short_id().to_string()),
        shown,
        linked_from,
        gate,
        required_by,
    }))
}

/// An item with what the item page shows beside it: the issues linking it,
/// and, for an item of the gate registry, its gate and how many issues
/// require it.
#[derive(Debug, Serialize)]
struct ItemPage {
    #[serde(flatten)]
    shown: jit::commands::ItemShowResult,
    issue_short_id: Option<String>,
    linked_from: Vec<LinkingIssue>,
    gate: Option<GateDefinition>,
    required_by: Option<usize>,
}

/// An issue linking an item, with the namespaces it links through.
#[derive(Debug, Serialize)]
struct LinkingIssue {
    node: GraphNode,
    via: Vec<String>,
}

/// Where a resolution read's references are written, and the references:
/// markdown link destinations, `@`-tokens of prose, and labels.
#[derive(Debug, Default)]
struct ResolveQuery {
    issue: Option<String>,
    document: Option<String>,
    links: Vec<String>,
    addresses: Vec<String>,
    labels: Vec<String>,
}

impl ResolveQuery {
    /// Repeated `link`, `address`, and `label` keys; one `issue` and `document`.
    fn parse(raw: Option<&str>) -> Self {
        form_urlencoded::parse(raw.unwrap_or_default().as_bytes()).fold(
            Self::default(),
            |mut query, (key, value)| {
                let value = value.into_owned();
                match key.as_ref() {
                    "issue" => query.issue = Some(value),
                    "document" => query.document = Some(value),
                    "link" => query.links.push(value),
                    "address" => query.addresses.push(value),
                    "label" => query.labels.push(value),
                    _ => {}
                }
                query
            },
        )
    }
}

/// An address found at the start of a prose token, and where it leads.
#[derive(Debug, Serialize)]
struct ResolvedAddress {
    address: String,
    destination: jit::document::LinkDestination,
}

/// Where each reference leads, keyed as asked; `null` for one that leads nowhere.
#[derive(Debug, Serialize)]
struct ResolveResponse {
    links: std::collections::BTreeMap<String, Option<jit::document::LinkDestination>>,
    addresses: std::collections::BTreeMap<String, Option<ResolvedAddress>>,
    labels: std::collections::BTreeMap<String, Option<jit::document::LinkDestination>>,
}

/// Where references written in an issue description (`issue`) or a document
/// (`document`, a repository path) lead, resolved by the core over the cached
/// capture: the reader never parses addresses or resolves paths itself.
async fn resolve_links<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    RequestState(state): RequestState<S>,
    RawQuery(raw): RawQuery,
) -> Result<Json<ResolveResponse>, ApiFailure> {
    use jit::document::{resolve_address_token, resolve_destination, resolve_label, LinkOrigin};
    let query = ResolveQuery::parse(raw.as_deref());
    let issue = match query.issue.clone() {
        Some(requested) => Some(resolve_issue(&state, requested).await?),
        None => None,
    };
    let snapshot = capture_snapshot(&state).await?;
    let facts = link_facts(&state, &snapshot).await?;
    execute_blocking(&state, move |executor| {
        let context = executor
            .documents()
            .link_context_with(&snapshot.issues, std::borrow::Cow::Borrowed(&facts))?;
        let origin = LinkOrigin {
            document: query.document.as_deref(),
            issue: issue.as_ref(),
        };
        Ok(Json(ResolveResponse {
            links: query
                .links
                .iter()
                .map(|link| (link.clone(), resolve_destination(link, origin, &context)))
                .collect(),
            addresses: query
                .addresses
                .iter()
                .map(|token| {
                    let resolved =
                        resolve_address_token(token, &context).map(|(address, destination)| {
                            ResolvedAddress {
                                address,
                                destination,
                            }
                        });
                    (token.clone(), resolved)
                })
                .collect(),
            labels: query
                .labels
                .iter()
                .map(|label| (label.clone(), resolve_label(label, &context)))
                .collect(),
        }))
    })
    .await
}

/// Query parameters of an event page.
#[derive(Debug, Deserialize)]
struct EventPageQuery {
    /// Most events to return; the core caps it.
    limit: Option<usize>,
    /// Cursor of the page's end: a `next` from an earlier page.
    before: Option<String>,
}

/// Events in a page when the request names no `limit`.
const DEFAULT_EVENT_PAGE: usize = 100;

/// A page of the event log, newest first, in the list envelope, with the
/// cursor of the next older page.
#[derive(Debug, Serialize)]
struct EventPageResponse {
    count: usize,
    events: Vec<jit::domain::Event>,
    next: Option<jit::domain::event_log::EventCursor>,
    /// The issues the page's events name, with their ancestors, as graph nodes.
    nodes: Vec<GraphNode>,
}

/// The newest events before `before`, read backwards from the log's end,
/// with the graph nodes of the issues they name.
async fn list_events<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
    Query(params): Query<EventPageQuery>,
    RequestState(state): RequestState<S>,
) -> Result<Json<EventPageResponse>, ApiFailure> {
    let page = execute_blocking(&state, move |executor| {
        let before = params
            .before
            .map(|cursor| {
                cursor
                    .parse()
                    .map_err(|error| InvalidArgumentError::new(format!("{error}")))
            })
            .transpose()?;
        executor
            .events()
            .page(params.limit.unwrap_or(DEFAULT_EVENT_PAGE), before)
    })
    .await?;
    let named: Vec<IssueId> = page
        .events
        .iter()
        .filter_map(|event| event.issue_id().cloned())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let snapshot = capture_snapshot(&state).await?;
    let ids = scope_ids(&state, &snapshot, &ReadScope::Named(named)).await?;
    let nodes = scoped_nodes(&*capture_index(&state, &snapshot).await?, &ids);
    Ok(Json(EventPageResponse {
        count: page.events.len(),
        events: page.events,
        next: page.next,
        nodes,
    }))
}

/// SSE stream of change events
async fn events_stream<S: IssueStore + RepositoryStateStore>(
    State(state): State<AppState<S>>,
) -> impl IntoResponse {
    sse::change_stream(&state.tracker, state.shutdown.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum_test::TestServer;
    use jit::commands::test_helpers::ExecutorTestAccess;
    use jit::commands::test_helpers::{memory_executor_declaring, MemoryDeclarations};
    use jit::domain::Priority;
    use jit::storage::{InMemoryStorage, JsonFileStorage, PathReadError};
    use jit::test_utils::add_reducing_edge;
    use jit::test_utils::setup_test_repo_with_config;

    use crate::watcher::ChangeTracker;

    fn taxonomy_config() -> String {
        format!(
            "[worktree]\nenforce_leases = \"off\"\n\n{}",
            jit::test_taxonomy::test_taxonomy().config_fragment()
        )
    }

    fn test_app<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
        executor: CommandExecutor<S>,
    ) -> TestServer {
        test_app_with_cache(executor).0
    }

    /// A test server and the projection cache it reads through.
    fn test_app_with_cache<S: IssueStore + RepositoryStateStore + Send + Sync + 'static>(
        executor: CommandExecutor<S>,
    ) -> (TestServer, Arc<ProjectionCache>) {
        let cache = Arc::new(ProjectionCache::default());
        let state = AppState {
            executor: Arc::new(executor),
            tracker: Arc::new(ChangeTracker::new(16)),
            capture_cache: cache.clone(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        (TestServer::new(create_routes(state)).unwrap(), cache)
    }

    #[tokio::test]
    async fn test_execute_blocking_runs_executor_work_outside_async_worker() {
        let state = AppState {
            executor: Arc::new(memory_executor_declaring(
                InMemoryStorage::new(),
                MemoryDeclarations::default(),
            )),
            tracker: Arc::new(ChangeTracker::new(16)),
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let async_thread = std::thread::current().id();
        let blocking_thread = execute_blocking(&state, |_| {
            Ok::<_, anyhow::Error>(std::thread::current().id())
        })
        .await
        .unwrap();
        assert_ne!(blocking_thread, async_thread);
    }

    #[tokio::test]
    async fn test_request_state_serves_each_request_through_a_fresh_declaration_memo() {
        type Memo = Arc<jit::declarations::DeclarationMemo>;
        let state = AppState {
            executor: Arc::new(memory_executor_declaring(
                InMemoryStorage::new(),
                MemoryDeclarations::default(),
            )),
            tracker: Arc::new(ChangeTracker::new(16)),
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let startup: Memo = Arc::clone(state.executor.storage().declaration_memo());
        let served = Arc::new(std::sync::Mutex::new(Vec::<Memo>::new()));
        let probe = {
            let served = Arc::clone(&served);
            move |RequestState(state): RequestState<InMemoryStorage>| async move {
                served
                    .lock()
                    .unwrap()
                    .push(Arc::clone(state.executor.storage().declaration_memo()));
            }
        };
        let server =
            TestServer::new(Router::new().route("/probe", get(probe)).with_state(state)).unwrap();

        server.get("/probe").await.assert_status_ok();
        server.get("/probe").await.assert_status_ok();

        let served = served.lock().unwrap();
        assert_eq!(served.len(), 2);
        assert!(!Arc::ptr_eq(&served[0], &served[1]));
        assert!(served.iter().all(|memo| !Arc::ptr_eq(memo, &startup)));
    }

    #[tokio::test]
    async fn test_execute_blocking_classifies_executor_failure() {
        let state = AppState {
            executor: Arc::new(memory_executor_declaring(
                InMemoryStorage::new(),
                MemoryDeclarations::default(),
            )),
            tracker: Arc::new(ChangeTracker::new(16)),
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let result = execute_blocking(&state, |_| {
            Err::<(), _>(InvalidArgumentError::new("invalid input").into())
        })
        .await;
        assert_eq!(result.unwrap_err().status(), StatusCode::BAD_REQUEST);
    }

    fn status_of_error(error: impl Into<anyhow::Error>) -> StatusCode {
        status_of(classify(&error.into()).error.code)
    }

    #[test]
    fn test_status_of_maps_each_error_class_to_its_http_status() {
        let expected = [
            (ErrorCode::IssueNotFound, StatusCode::NOT_FOUND),
            (ErrorCode::DocumentNotFound, StatusCode::NOT_FOUND),
            (ErrorCode::InvalidArgument, StatusCode::BAD_REQUEST),
            (ErrorCode::AmbiguousId, StatusCode::BAD_REQUEST),
            (ErrorCode::MethodNotAllowed, StatusCode::METHOD_NOT_ALLOWED),
            (ErrorCode::CycleDetected, StatusCode::CONFLICT),
            (
                ErrorCode::ValidationFailed,
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (ErrorCode::PermissionDenied, StatusCode::FORBIDDEN),
            (ErrorCode::LockTimeout, StatusCode::SERVICE_UNAVAILABLE),
            (
                ErrorCode::RetryableConflict,
                StatusCode::SERVICE_UNAVAILABLE,
            ),
            (ErrorCode::IoError, StatusCode::INTERNAL_SERVER_ERROR),
            (ErrorCode::ParseError, StatusCode::INTERNAL_SERVER_ERROR),
        ];
        for (code, status) in expected {
            assert_eq!(status_of(code), status, "{code:?}");
        }
        assert!(ErrorCode::ALL
            .into_iter()
            .map(status_of)
            .all(|status| status.is_client_error() || status.is_server_error()));
    }

    #[test]
    fn test_reject_reports_path_read_errors_by_what_they_describe() {
        let status = |error: PathReadError| reject(error).status();
        assert_eq!(
            status(PathReadError::NotFound("a".into())),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            status(PathReadError::CommitNotFound("abc1234".into())),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            status(PathReadError::InvalidPath("../x".into())),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            status(PathReadError::OutsideRepoRoot("link".into())),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            status(PathReadError::Other(anyhow::anyhow!("disk fault"))),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    fn unreadable_gate_run() -> (
        tempfile::TempDir,
        TestServer,
        IssueId,
        GateRunId,
        anyhow::Error,
    ) {
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        let gate_key: jit::domain::identity::GateKey = "review".parse().unwrap();
        jit::test_harness::declare_gate(
            &executor,
            &gate_key,
            "Review",
            jit::declarations::GateMode::Manual,
            None,
        );
        let id = executor
            .issues()
            .create_issue(
                "Gated".to_string(),
                String::new(),
                Priority::Normal,
                vec![gate_key.clone()],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;
        executor
            .gates()
            .pass_gate(&id, &gate_key, Some("human:reviewer".to_string()), false)
            .unwrap();
        let run = executor
            .gates()
            .get_last_gate_run(&id, &gate_key)
            .unwrap()
            .and_then(jit::commands::NamedGateRun::into_recorded)
            .unwrap();
        let result = temp.path().join(".jit").join(
            jit::repository_state::VirtualPath::gate_run_record(&id, &run.run_id)
                .relative()
                .as_path(),
        );
        std::fs::write(result, "{").unwrap();
        let failure = executor
            .gates()
            .get_gate_run_result(&id, &run.run_id)
            .unwrap_err();
        (temp, test_app(executor), id, run.run_id, failure)
    }

    #[tokio::test]
    async fn test_get_gate_run_reports_an_unreadable_result_as_a_server_error() {
        let (_temp, server, id, run_id, failure) = unreadable_gate_run();
        let expected = status_of_error(failure);

        let response = server
            .get(&format!("/issues/{id}/gate-runs/{run_id}"))
            .await;

        response.assert_status(expected);
        assert_eq!(expected, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_list_gate_runs_reports_an_unreadable_result_as_a_server_error() {
        let (_temp, server, id, _run_id, failure) = unreadable_gate_run();
        let expected = status_of_error(failure);

        let response = server.get(&format!("/issues/{id}/gate-runs")).await;

        response.assert_status(expected);
        assert_eq!(expected, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_reject_answers_with_the_classification_as_the_body() {
        let classification = |error: anyhow::Error| serde_json::to_value(classify(&error)).unwrap();

        let (_temp, server, id, _run_id, failure) = unreadable_gate_run();
        let server_error = server.get(&format!("/issues/{id}/gate-runs")).await;
        assert!(server_error.status_code().is_server_error());
        assert_eq!(
            server_error.json::<serde_json::Value>(),
            classification(failure)
        );

        let malformed: axum::http::Uri = "/search?q=x&limit=many".parse().unwrap();
        let refusal = axum::extract::Query::<SearchQuery>::try_from_uri(&malformed).unwrap_err();
        let client_error = server
            .get(malformed.path())
            .add_query_param("q", "x")
            .add_query_param("limit", "many")
            .await;
        assert!(client_error.status_code().is_client_error());
        assert_eq!(
            client_error.json::<serde_json::Value>(),
            classification(InvalidArgumentError::new(refusal.to_string()).into())
        );

        let wrong_method = server.post("/issues").await;
        assert!(wrong_method.status_code().is_client_error());
        assert_eq!(
            wrong_method.json::<serde_json::Value>(),
            classification(MethodNotAllowedError::new("POST", "/issues").into())
        );
    }

    #[tokio::test]
    async fn test_create_routes_refuses_an_unserved_method_with_its_allow_header() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations::default(),
        ));

        let response = server.post("/issues").await;

        response.assert_status(status_of_error(MethodNotAllowedError::new(
            "POST", "/issues",
        )));
        assert_eq!(response.status_code(), StatusCode::METHOD_NOT_ALLOWED);
        let allow = response.header(axum::http::header::ALLOW);
        assert!(allow
            .to_str()
            .unwrap()
            .split(',')
            .any(|method| method == "GET"));
    }

    #[tokio::test]
    async fn test_get_issue_reports_an_ambiguous_prefix_as_a_bad_request() {
        let harness = jit::test_harness::TestHarness::new();
        for seed in [1, 2] {
            jit::test_harness::seed_memory_issue(
                &harness.storage,
                &jit::domain::Issue::draft(
                    jit::test_utils::issue_id(seed),
                    "Twin".into(),
                    "".into(),
                ),
            )
        }
        let prefix = "0000".parse().unwrap();
        let expected = status_of_error(
            harness
                .executor
                .storage()
                .resolve_issue_id(&prefix)
                .unwrap_err(),
        );

        let response = test_app(harness.executor).get("/issues/0000").await;

        response.assert_status(expected);
        assert_eq!(expected, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_get_issue_reports_an_unreadable_index_as_a_server_error() {
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        std::fs::write(temp.path().join(".jit/index.json"), "{").unwrap();
        let prefix = "abcd".parse().unwrap();
        let expected = status_of_error(executor.storage().resolve_issue_id(&prefix).unwrap_err());

        let response = test_app(executor).get("/issues/abcd").await;

        response.assert_status(expected);
        assert_eq!(expected, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_search_reports_a_malformed_query_parameter_as_a_bad_request() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let expected = status_of_error(InvalidArgumentError::new("limit is not a number"));

        let response = server
            .get("/search")
            .add_query_param("q", "x")
            .add_query_param("limit", "many")
            .await;

        response.assert_status(expected);
        assert_eq!(expected, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_health_check() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server.get("/health").await;
        response.assert_status_ok();
        let body: serde_json::Value = response.json();
        assert_eq!(body["status"], "ok");
        assert_eq!(body["service"], "jit-api");
        assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
        assert!(body["project_name"].is_string());
    }

    #[tokio::test]
    async fn test_get_gates_returns_ok_with_gate_list() {
        let harness = jit::test_harness::TestHarness::new();
        let key: jit::domain::identity::GateKey = "review".parse().unwrap();
        jit::test_harness::declare_gate(
            &harness.executor,
            &key,
            "Review",
            jit::declarations::GateMode::Manual,
            None,
        );
        let server = test_app(harness.executor);

        let response = server.get("/gates").await;

        response.assert_status_ok();
        let gates: Vec<serde_json::Value> = response.json();
        assert!(
            gates
                .iter()
                .any(|gate| gate["key"] == "review" && gate["title"] == "Review"),
            "the response contains the declared gate: {gates:?}"
        );
    }

    #[tokio::test]
    async fn test_list_issues_applies_visibility_without_truncating_graph_capture() {
        let executor = memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        );
        let mut hidden = Issue::draft(
            jit::test_utils::issue_id(1),
            "Retired".into(),
            String::new(),
        );
        hidden.state = IssueState::Archived;
        hidden.archived_from = Some(IssueState::Done);
        let id = hidden.id.clone();
        jit::test_harness::seed_memory_issue(executor.storage(), &hidden);
        let server = test_app(executor);

        let listed = issue_list(server.get("/issues").await);
        assert!(listed.is_empty());
        let explicit_response = server
            .get("/issues")
            .add_query_param("state", "archived")
            .await;
        explicit_response.assert_status_ok();
        let explicit = issue_list(explicit_response);
        assert_eq!(explicit[0]["id"], id.to_string());
        let graph: serde_json::Value = server.get("/graph").await.json();
        assert_eq!(graph["nodes"][0]["id"], id.to_string());
    }

    #[tokio::test]
    async fn test_list_issues_empty() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server.get("/issues").await;
        response.assert_status_ok();
        assert!(issue_list(response).is_empty());
    }

    /// The issues of an issue-list response's `{count, issues}` envelope.
    fn issue_list(response: axum_test::TestResponse) -> Vec<serde_json::Value> {
        issue_list_body(&response.json())
    }

    /// The issues of a list envelope, whose count matches them.
    fn issue_list_body(body: &serde_json::Value) -> Vec<serde_json::Value> {
        assert_eq!(body["count"], body["issues"].as_array().unwrap().len());
        body["issues"].as_array().unwrap().clone()
    }

    #[tokio::test]
    async fn test_get_issue_not_found() {
        let executor = memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        );
        let missing = executor
            .storage()
            .resolve_issue_id(&"nonexistent".parse().unwrap())
            .unwrap_err();
        let expected = status_of_error(missing);
        let response = test_app(executor).get("/issues/nonexistent").await;
        response.assert_status(expected);
        assert_eq!(expected, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_get_issue_reports_an_unreadable_issue_as_a_server_error() {
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        let id = executor
            .issues()
            .create_issue(
                "Broken".to_string(),
                "desc".to_string(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;
        std::fs::write(temp.path().join(format!(".jit/issues/{id}.json")), "{").unwrap();
        let expected = status_of_error(executor.issues().show_issue(&id).unwrap_err());

        let response = test_app(executor).get(&format!("/issues/{id}")).await;

        response.assert_status(expected);
        assert_eq!(expected, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_get_issue_rejects_too_short_id_prefix() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server.get("/issues/abc").await;
        response.assert_status(StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_gate_run_list_rejects_malformed_gate_key_at_extraction() {
        let (server, id, _) = dependent_pair_server();
        let malformed = status_of_error("Bad_Key".parse::<GateKey>().unwrap_err());
        assert_eq!(malformed, StatusCode::BAD_REQUEST);
        server
            .get(&format!("/issues/{id}/gate-runs"))
            .add_query_param("gate_key", "Bad_Key")
            .await
            .assert_status(malformed);
        server
            .get(&format!("/issues/{id}/gate-runs"))
            .add_query_param("gate_key", "unknown-gate")
            .await
            .assert_status_ok();
    }

    #[tokio::test]
    async fn test_get_gate_run_returns_not_found_under_another_issues_path() {
        let harness = jit::test_harness::TestHarness::new();
        let gate_key = "review".parse().unwrap();
        harness.add_gate(
            &gate_key,
            "Review",
            "Manual review",
            jit::declarations::GateMode::Manual,
            None,
        );
        let owner = harness.create_issue_with_gates("Run owner", vec![gate_key.clone()]);
        let other = harness.create_issue("Other issue");
        harness
            .executor
            .gates()
            .pass_gate(&owner, &gate_key, Some("human:reviewer".to_string()), false)
            .unwrap();
        let run = harness
            .executor
            .gates()
            .get_last_gate_run(&owner, &gate_key)
            .unwrap()
            .and_then(jit::commands::NamedGateRun::into_recorded)
            .unwrap();
        let server = test_app(harness.executor);

        server
            .get(&format!("/issues/{owner}/gate-runs/{}", run.run_id))
            .await
            .assert_status_ok();
        server
            .get(&format!("/issues/{other}/gate-runs/{}", run.run_id))
            .await
            .assert_status(StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_get_gate_run_reports_a_malformed_run_id_as_a_bad_request_and_an_unknown_one_missing(
    ) {
        let (server, id, _) = dependent_pair_server();
        let malformed = status_of_error("not-a-run-id".parse::<GateRunId>().unwrap_err());
        assert_eq!(malformed, StatusCode::BAD_REQUEST);

        server
            .get(&format!("/issues/{id}/gate-runs/not-a-run-id"))
            .await
            .assert_status(malformed);
        server
            .get(&format!(
                "/issues/{id}/gate-runs/{}",
                jit::test_utils::gate_run_id(1)
            ))
            .await
            .assert_status(StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_list_issues_returns_retryable_status_for_pending_redo_and_retries() {
        let (temp, executor) = setup_test_repo_with_config(&taxonomy_config()).unwrap();
        let scratch = temp.path().join(".jit/tmp");
        std::fs::create_dir_all(&scratch).unwrap();
        let record = scratch.join("redo.record");
        std::fs::write(&record, b"pending").unwrap();
        let server = test_app(executor);
        server
            .get("/issues")
            .await
            .assert_status(StatusCode::SERVICE_UNAVAILABLE);
        assert!(record.exists());
        std::fs::remove_file(record).unwrap();
        server.get("/issues").await.assert_status_ok();
    }

    #[tokio::test]
    async fn test_list_and_graph_share_snapshot_while_artifacts_remain_live() {
        let (temp, executor) = setup_test_repo_with_config("").unwrap();
        let id = executor
            .issues()
            .create_issue(
                "First".into(),
                String::new(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;
        let dir = executor
            .documents()
            .resolve_issue_document_directory(&id)
            .unwrap()
            .directory;
        std::fs::create_dir_all(temp.path().join(&dir)).unwrap();
        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker: tracker.clone(),
            capture_cache: Default::default(),
            project_name: "test".into(),
            shutdown: CancellationToken::new(),
        };
        let executor = state.executor.clone();
        let server = TestServer::new(create_routes(state)).unwrap();
        let graph: serde_json::Value = server.get("/graph").await.json();
        assert_eq!(graph["count"], 1);
        executor
            .issues()
            .create_issue(
                "Second".into(),
                String::new(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap();
        let first = temp.path().join(&dir).join("first.md");
        let second = temp.path().join(&dir).join("second.md");
        std::fs::write(&first, "first").unwrap();
        let docs = |body: &serde_json::Value| {
            body["issues"][0]["documents"]
                .as_array()
                .unwrap()
                .iter()
                .map(|doc| doc["path"].as_str().unwrap().to_string())
                .collect::<Vec<_>>()
        };
        let listed: serde_json::Value = server.get("/issues").await.json();
        assert_eq!(listed["count"], 1);
        assert!(docs(&listed).iter().any(|path| path.ends_with("first.md")));
        std::fs::rename(&first, &second).unwrap();
        let listed: serde_json::Value = server.get("/issues").await.json();
        assert!(docs(&listed).iter().any(|path| path.ends_with("second.md")));
        assert!(!docs(&listed).iter().any(|path| path.ends_with("first.md")));
        std::fs::remove_file(&second).unwrap();
        let listed: serde_json::Value = server.get("/issues").await.json();
        assert!(docs(&listed).is_empty());
        tracker.notify_change();
        let listed: serde_json::Value = server.get("/issues").await.json();
        assert_eq!(listed["count"], 2);
    }

    #[tokio::test]
    async fn test_graph_reloads_hierarchy_after_configuration_invalidation() {
        let (temp, executor) = setup_test_repo_with_config(&taxonomy_config()).unwrap();
        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker: tracker.clone(),
            capture_cache: Default::default(),
            project_name: "test".into(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();
        server.get("/graph").await.assert_status_ok();
        let config = temp.path().join(".jit/config.toml");
        let original = std::fs::read(&config).unwrap();
        std::fs::write(
            &config,
            jit::test_taxonomy::invalid_hierarchy_config_fragment(),
        )
        .unwrap();
        tracker.notify_change();
        server
            .get("/graph")
            .await
            .assert_status(StatusCode::INTERNAL_SERVER_ERROR);
        std::fs::write(&config, original).unwrap();
        tracker.notify_change();
        server.get("/graph").await.assert_status_ok();
    }

    #[tokio::test]
    async fn test_list_issues_with_data() {
        let executor = Arc::new(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));

        let _id1 = executor
            .issues()
            .create_issue(
                "Issue 1".to_string(),
                "Description".to_string(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;
        let _id2 = executor
            .issues()
            .create_issue(
                "Issue 2".to_string(),
                "Description".to_string(),
                Priority::High,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor,
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let app = create_routes(state);
        let server = TestServer::new(app).unwrap();

        let response = server.get("/issues").await;
        response.assert_status_ok();
        assert_eq!(issue_list(response).len(), 2);
    }

    fn dependent_pair_server() -> (TestServer, IssueId, IssueId) {
        let executor = Arc::new(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let create = |title: &str| {
            executor
                .issues()
                .create_issue(
                    title.to_string(),
                    "Description".to_string(),
                    Priority::Normal,
                    vec![],
                    vec![],
                    None,
                    None,
                    None,
                    false,
                )
                .unwrap()
                .issue
                .id
        };
        let dependency = create("Dependency");
        let dependent = create("Dependent");
        add_reducing_edge(&executor, &dependent, &dependency).unwrap();
        let state = AppState {
            executor,
            tracker: Arc::new(ChangeTracker::new(16)),
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        (
            TestServer::new(create_routes(state)).unwrap(),
            dependent,
            dependency,
        )
    }

    fn assert_serves_short_ids(issue: &serde_json::Value, id: &IssueId, dependency: &IssueId) {
        assert_eq!(issue["id"], id.as_str());
        assert_eq!(issue["short_id"], id.short_id());
        let entries = issue["dependencies"].as_array().unwrap();
        assert!(entries
            .iter()
            .any(|entry| entry["id"] == dependency.as_str()
                && entry["short_id"] == dependency.short_id()));
    }

    #[tokio::test]
    async fn test_get_issue_serves_domain_short_ids_for_issue_and_dependencies() {
        let (server, dependent, dependency) = dependent_pair_server();

        let response = server.get(&format!("/issues/{}", dependent)).await;

        response.assert_status_ok();
        assert_serves_short_ids(&response.json(), &dependent, &dependency);
    }

    #[tokio::test]
    async fn test_list_issues_serves_domain_short_ids_for_every_issue() {
        let (server, dependent, dependency) = dependent_pair_server();

        let response = server.get("/issues").await;

        response.assert_status_ok();
        let issues = issue_list(response);
        let served = |id: &IssueId| issues.iter().find(|issue| issue["id"] == id.as_str());
        assert_serves_short_ids(served(&dependent).unwrap(), &dependent, &dependency);
        assert_eq!(
            served(&dependency).unwrap()["short_id"],
            dependency.short_id()
        );
    }

    #[tokio::test]
    async fn test_get_graph_serves_domain_short_id_for_every_node() {
        let (server, dependent, dependency) = dependent_pair_server();

        let response = server.get("/graph").await;

        response.assert_status_ok();
        let graph: GraphData = response.json();
        for id in [&dependent, &dependency] {
            let node = graph.nodes.iter().find(|node| &node.id == id).unwrap();
            assert_eq!(node.short_id, id.short_id());
        }
    }

    #[tokio::test]
    async fn test_get_graph() {
        let executor = Arc::new(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));

        let id1 = executor
            .issues()
            .create_issue(
                "Issue 1".to_string(),
                "Description".to_string(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;
        let id2 = executor
            .issues()
            .create_issue(
                "Issue 2".to_string(),
                "Description".to_string(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;

        add_reducing_edge(&executor, &id2, &id1).unwrap();

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor,
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let app = create_routes(state);
        let server = TestServer::new(app).unwrap();

        let response = server.get("/graph").await;
        response.assert_status_ok();
        let graph: GraphData = response.json();
        assert_eq!(graph.nodes.len(), 2);
        assert_eq!(graph.edges.len(), 1);
        assert_eq!(graph.edges[0].from, id2);
        assert_eq!(graph.edges[0].to, id1);
    }

    #[tokio::test]
    async fn test_get_graph_returns_server_error_for_invalid_hierarchy() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&jit::test_taxonomy::invalid_hierarchy_config_fragment()),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        ));

        server
            .get("/graph")
            .await
            .assert_status(StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_get_graph_body_carries_node_count() {
        let executor = Arc::new(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let new = |title: &str| {
            executor
                .issues()
                .create_issue(
                    title.to_string(),
                    String::new(),
                    Priority::Normal,
                    vec![],
                    vec![],
                    None,
                    None,
                    None,
                    false,
                )
                .unwrap()
                .issue
                .id
        };
        let (id1, id2) = (new("Issue 1"), new("Issue 2"));
        new("Issue 3");
        add_reducing_edge(&executor, &id2, &id1).unwrap();

        let state = AppState {
            executor,
            tracker: Arc::new(ChangeTracker::new(16)),
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();

        let response = server.get("/graph").await;
        response.assert_status_ok();
        let body: serde_json::Value = response.json();

        assert_eq!(body["count"], 3);
        assert_eq!(body["nodes"].as_array().unwrap().len(), 3);
        assert_eq!(body["edges"].as_array().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn test_get_graph_nodes_carry_resolved_hierarchy() {
        let executor = Arc::new(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let new = |title: &str, labels: Vec<String>| {
            executor
                .issues()
                .create_issue(
                    title.to_string(),
                    String::new(),
                    Priority::Normal,
                    vec![],
                    labels,
                    None,
                    None,
                    None,
                    false,
                )
                .unwrap()
                .issue
                .id
        };
        let taxonomy = jit::test_taxonomy::test_taxonomy();
        let container_type = taxonomy.type_at_level(2);
        let leaf_type = taxonomy.type_at_level(4);
        let container = new("Container", vec![format!("type:{container_type}")]);
        let leaf = new("Leaf", vec![format!("type:{leaf_type}")]);
        add_reducing_edge(&executor, &container, &leaf).unwrap();

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor,
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();

        let response = server.get("/graph").await;
        response.assert_status_ok();
        let body: serde_json::Value = response.json();
        let node = |id: &str| -> serde_json::Value {
            body["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|n| n["id"] == serde_json::Value::String(id.to_string()))
                .expect("node in payload")
                .clone()
        };

        let leaf_node = node(leaf.as_str());
        assert_eq!(leaf_node["type"], leaf_type);
        assert_eq!(leaf_node["parent"], container.as_str());
        assert_eq!(leaf_node["cluster"], container.as_str());
        assert_eq!(leaf_node["children"], serde_json::json!([]));
        assert_eq!(leaf_node["rank"], 0);

        let container_node = node(container.as_str());
        assert_eq!(container_node["type"], container_type);
        assert_eq!(container_node["parent"], serde_json::Value::Null);
        assert_eq!(container_node["cluster"], container.as_str());
        assert_eq!(container_node["children"], serde_json::json!([leaf]));
        assert_eq!(container_node["rank"], 1);
    }

    #[tokio::test]
    async fn test_get_graph_untyped_node_has_null_type() {
        let storage = InMemoryStorage::new();
        // The repository declares a default type, so an issue reaches the store
        // without a `type:` label only when it is seeded rather than created.
        let untyped = jit::domain::Issue::draft(
            jit::test_utils::issue_id(1),
            "Untyped".to_string(),
            String::new(),
        );
        storage.seed_issue_fixture(&untyped);

        let executor = Arc::new(memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor,
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();

        let response = server.get("/graph").await;
        response.assert_status_ok();
        let body: serde_json::Value = response.json();
        let node = &body["nodes"][0];
        assert_eq!(node["type"], serde_json::Value::Null);
        assert_eq!(node["parent"], serde_json::Value::Null);
        assert_eq!(node["cluster"], serde_json::Value::Null);
        assert_eq!(node["rank"], 0);
    }

    #[tokio::test]
    async fn test_search_endpoint_requires_query() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server.get("/search").await;
        assert!(response.status_code() != StatusCode::OK);
    }

    #[tokio::test]
    async fn test_search_endpoint_empty_results() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server.get("/search?q=nonexistent").await;

        if response.status_code() == StatusCode::OK {
            let search_response: SearchResponse = response.json();
            assert_eq!(search_response.query, "nonexistent");
            assert_eq!(search_response.total, 0);
            assert_eq!(search_response.results.len(), 0);
        }
    }

    #[tokio::test]
    async fn test_search_response_structure() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server.get("/search?q=test&limit=10").await;

        if response.status_code() == StatusCode::OK {
            let search_response: SearchResponse = response.json();
            assert_eq!(search_response.query, "test");
            let _duration = search_response.duration_ms;
            assert_eq!(search_response.total, search_response.results.len());
        }
    }

    #[tokio::test]
    async fn test_search_only_searches_issue_documents() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let _response = server.get("/search?q=test").await;
    }

    #[tokio::test]
    async fn test_get_hierarchy() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server.get("/config/hierarchy").await;
        response.assert_status_ok();
        let data: HierarchyResponse = response.json();
        // REQ-05 (jit:0439da41): with the named bundles gone, a repository that
        // declares no icons still receives the level-keyed defaults for every
        // type it declared.
        assert_eq!(
            data.icons.keys().collect::<std::collections::BTreeSet<_>>(),
            data.types.keys().collect::<std::collections::BTreeSet<_>>(),
        );
        for (left, left_level) in &data.types {
            for (right, right_level) in &data.types {
                assert_eq!(
                    data.icons[left] == data.icons[right],
                    left_level == right_level,
                    "{left} (level {left_level}) and {right} (level {right_level}) \
                     must share an icon exactly when they share a level",
                );
            }
        }
    }

    #[tokio::test]
    async fn test_get_namespaces() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server.get("/config/namespaces").await;
        response.assert_status_ok();
        let data: NamespacesResponse = response.json();
        assert!(!data.namespaces.is_empty());

        for (_, ns_info) in data.namespaces {
            assert!(!ns_info.description.is_empty());
        }
    }

    /// A harness declaring the shipped item kinds, with one issue carrying two
    /// requirement items.
    fn item_harness() -> jit::test_harness::TestHarness {
        let harness = jit::test_harness::TestHarness::new().with_item_kinds();
        harness.create_issue_with_desc(
            "Items",
            "## Success Criteria\n\n- [hard] REQ-01: atomic writes\n- [hard] REQ-02: cycle check\n",
        );
        harness
    }

    #[tokio::test]
    async fn test_list_items_serves_the_core_item_list_for_the_kind_filter() {
        let harness = item_harness();
        let expected = serde_json::to_value(
            harness
                .executor
                .items()
                .list_items(Some("requirement"))
                .unwrap(),
        )
        .unwrap();
        let server = test_app(harness.executor);

        let response = server
            .get("/items")
            .add_query_param("kind", "requirement")
            .await;

        response.assert_status_ok();
        let body: serde_json::Value = response.json();
        assert_eq!(body, expected);
        assert_eq!(body["count"], body["items"].as_array().unwrap().len());
    }

    #[tokio::test]
    async fn test_list_items_for_an_issue_serves_the_core_items_that_issue_declares() {
        let harness = item_harness();
        let other = harness.create_issue_with_desc(
            "Other",
            "## Success Criteria\n\n- [hard] REQ-01: elsewhere\n",
        );
        let expected =
            serde_json::to_value(harness.executor.items().items_declared_by(&other).unwrap())
                .unwrap();
        let server = test_app(harness.executor);

        let response = server
            .get("/items")
            .add_query_param("issue", other.short_id().to_string())
            .await;

        response.assert_status_ok();
        let body: serde_json::Value = response.json();
        assert_eq!(body, expected);
        assert_eq!(body["count"], 1);
    }

    #[tokio::test]
    async fn test_search_items_serves_the_core_search_for_the_query() {
        let harness = item_harness();
        let expected = serde_json::to_value(
            harness
                .executor
                .items()
                .search_items("atomic", None)
                .unwrap(),
        )
        .unwrap();
        let server = test_app(harness.executor);

        let response = server
            .get("/items/search")
            .add_query_param("q", "atomic")
            .await;

        response.assert_status_ok();
        assert_eq!(response.json::<serde_json::Value>(), expected);
    }

    #[tokio::test]
    async fn test_show_item_serves_the_resolved_item_and_reports_an_unknown_one_missing() {
        let harness = item_harness();
        let listed = harness
            .executor
            .items()
            .list_items(Some("requirement"))
            .unwrap();
        let address = listed.items[0].qualified_id.clone();
        let expected =
            serde_json::to_value(harness.executor.items().show_item(&address).unwrap()).unwrap();
        let unknown = address.replace("REQ-01", "REQ-99");
        let server = test_app(harness.executor);

        let found = server
            .get("/items/show")
            .add_query_param("id", &address)
            .await;
        let missing = server
            .get("/items/show")
            .add_query_param("id", &unknown)
            .await;

        found.assert_status_ok();
        let page = found.json::<serde_json::Value>();
        expected
            .as_object()
            .unwrap()
            .iter()
            .for_each(|(key, value)| assert_eq!(&page[key], value, "{key}"));
        missing.assert_status(StatusCode::NOT_FOUND);
    }

    /// The first requirement-kind item of [`item_harness`], and one link
    /// namespace of its kind.
    fn linkable_item(harness: &jit::test_harness::TestHarness) -> (String, String) {
        let item = harness.executor.items().list_items(None).unwrap().items[0].clone();
        let namespace = harness
            .executor
            .items()
            .kinds()
            .unwrap()
            .into_iter()
            .find(|kind| kind.name() == item.kind)
            .and_then(|kind| kind.link_namespaces().first().cloned())
            .expect("the item's kind links through a namespace");
        (item.qualified_id, namespace)
    }

    #[tokio::test]
    async fn test_show_item_lists_the_issues_linking_it_through_its_kinds_namespaces() {
        let harness = item_harness();
        let (address, namespace) = linkable_item(&harness);
        let seed = |n: u128, label: String| {
            let mut issue = Issue::draft(
                jit::test_utils::issue_id(n),
                format!("Issue {n}"),
                String::new(),
            );
            issue.labels = vec![label];
            jit::test_harness::seed_memory_issue(harness.executor.storage(), &issue);
            issue.id
        };
        let linking = seed(77, format!("{namespace}:{address}"));
        seed(78, format!("unlinked:{address}"));
        let server = test_app(harness.executor);

        let page: serde_json::Value = server
            .get("/items/show")
            .add_query_param("id", &address)
            .await
            .json();

        assert_eq!(
            page["linked_from"],
            serde_json::json!([{"node": page["linked_from"][0]["node"], "via": [namespace]}])
        );
        assert_eq!(page["linked_from"][0]["node"]["id"], linking.as_str());
        assert_eq!(page["gate"], serde_json::Value::Null);
    }

    /// A project source lives outside the tracker, so the capture's version
    /// misses its edits: a label naming an item the source defines only after
    /// the backlinks were first read still lists on the item's page.
    #[tokio::test]
    async fn test_show_item_lists_a_link_to_a_project_item_defined_after_the_first_read() {
        const GLOSSARY: &str = "[item_kinds.glossary]\n\
            section = \"success_criteria\"\n\
            id-pattern = \"GLOSS-[0-9]+\"\n\
            markers = []\n\
            link-namespaces = [\"defines\"]\n\
            scope = \"project\"\n\
            source = \"project-items.md\"\n\
            source-of-truth = \"markdown-first\"\n";
        let storage = InMemoryStorage::new();
        let shared = storage.clone();
        jit::test_harness::seed_memory_repository_file(
            &shared,
            "project-items.md",
            "## Success Criteria\n\n- GLOSS-01: one\n",
        );
        let executor = memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(GLOSSARY),
                ..MemoryDeclarations::default()
            },
        );
        let mut linker = Issue::draft(jit::test_utils::issue_id(5), "Linker".into(), String::new());
        linker.labels = vec!["defines:@/glossary/GLOSS-02".into()];
        jit::test_harness::seed_memory_issue(executor.storage(), &linker);
        let server = test_app(executor);
        let linked = |page: serde_json::Value| page["linked_from"].as_array().map(Vec::len);
        let first: serde_json::Value = server
            .get("/items/show")
            .add_query_param("id", "@/glossary/GLOSS-01")
            .await
            .json();
        assert_eq!(linked(first), Some(0));

        jit::test_harness::seed_memory_repository_file(
            &shared,
            "project-items.md",
            "## Success Criteria\n\n- GLOSS-01: one\n- GLOSS-02: two\n",
        );
        let page: serde_json::Value = server
            .get("/items/show")
            .add_query_param("id", "@/glossary/GLOSS-02")
            .await
            .json();

        assert_eq!(linked(page.clone()), Some(1));
        assert_eq!(page["linked_from"][0]["node"]["id"], linker.id.as_str());
    }

    /// Each reference comes back under the key it was asked by, resolved by
    /// the core: a link destination, the address that starts a prose token,
    /// and a link label; one that leads nowhere is null.
    #[tokio::test]
    async fn test_resolve_links_answers_each_reference_under_its_own_key() {
        let harness = item_harness();
        let (address, namespace) = linkable_item(&harness);
        let server = test_app(harness.executor);
        let label = format!("{namespace}:{address}");
        let token = format!("{address}).");
        let dangling = address.replace("REQ-01", "REQ-99");

        let body: serde_json::Value = server
            .get("/resolve")
            .add_query_param("link", "https://example.org/a")
            .add_query_param("link", "#top")
            .add_query_param("link", "mailto:a@example.org")
            .add_query_param("address", &token)
            .add_query_param("address", "@/no-such-kind/X")
            .add_query_param("address", &dangling)
            .add_query_param("label", &label)
            .await
            .json();

        assert_eq!(body["links"]["https://example.org/a"]["kind"], "external");
        assert_eq!(body["links"]["#top"]["kind"], "anchor");
        assert_eq!(
            body["links"]["mailto:a@example.org"],
            serde_json::Value::Null
        );
        assert_eq!(body["addresses"][&token]["address"], address.as_str());
        assert_eq!(
            body["addresses"]["@/no-such-kind/X"],
            serde_json::Value::Null
        );
        assert_eq!(
            body["labels"][&label],
            serde_json::json!({"kind": "item", "address": address})
        );
    }

    /// A container with an open and a closed member, a dependent of the open
    /// member, and `history` closed containers of two closed members each,
    /// seeded with explicit states and completion times.
    struct ScopedFixture {
        server: TestServer,
        cache: Arc<ProjectionCache>,
        container: IssueId,
        open: IssueId,
        closed: IssueId,
        dependent: IssueId,
    }

    fn scoped_fixture(history: u128) -> ScopedFixture {
        let executor = memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        );
        let taxonomy = jit::test_taxonomy::test_taxonomy();
        let at = |day: u32| {
            chrono::TimeZone::with_ymd_and_hms(&chrono::Utc, 2026, 1, day, 12, 0, 0).unwrap()
        };
        let seed =
            |n: u128, level: u8, state: IssueState, done: Option<u32>, deps: Vec<IssueId>| {
                let mut issue = Issue::draft(
                    jit::test_utils::issue_id(n),
                    format!("Issue {n}"),
                    String::new(),
                );
                issue.labels = vec![format!("type:{}", taxonomy.type_at_level(level))];
                issue.state = state;
                issue.done_at = done.map(at);
                issue.dependencies = deps;
                jit::test_harness::seed_memory_issue(executor.storage(), &issue);
                issue.id
            };
        let open = seed(1, 4, IssueState::Ready, None, vec![]);
        let closed = seed(2, 4, IssueState::Done, Some(2), vec![]);
        let container = seed(
            3,
            2,
            IssueState::InProgress,
            None,
            vec![open.clone(), closed.clone()],
        );
        let dependent = seed(4, 4, IssueState::Backlog, None, vec![open.clone()]);
        for k in 0..history {
            let base = 100 + 3 * k;
            let members = vec![
                seed(base, 4, IssueState::Done, Some(20), vec![]),
                seed(base + 1, 4, IssueState::Done, Some(20), vec![]),
            ];
            seed(base + 2, 2, IssueState::Done, Some(21), members);
        }
        let (server, cache) = test_app_with_cache(executor);
        ScopedFixture {
            server,
            cache,
            container,
            open,
            closed,
            dependent,
        }
    }

    fn node_ids(body: &serde_json::Value) -> std::collections::BTreeSet<String> {
        body["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|node| node["id"].as_str().unwrap().to_string())
            .collect()
    }

    fn ids(issues: &[&IssueId]) -> std::collections::BTreeSet<String> {
        issues.iter().map(|id| id.to_string()).collect()
    }

    /// A scoped read on a capture already indexed builds no index and looks up
    /// only the records it selects, so neither its answer nor its lookups grow
    /// with closed history outside its scope.
    #[tokio::test]
    async fn test_scoped_reads_on_a_warm_capture_look_up_the_same_records_at_any_closed_history() {
        let mut answers = Vec::new();
        for history in [0, 200] {
            let f = scoped_fixture(history);
            let reads = [
                ("/graph", vec![("scope", "open".to_string())]),
                (
                    "/graph",
                    vec![("scope", "around".to_string()), ("id", f.open.to_string())],
                ),
                (
                    "/graph",
                    vec![
                        ("scope", "under".to_string()),
                        ("id", f.container.to_string()),
                    ],
                ),
                ("/issues", vec![("under", f.container.to_string())]),
                (
                    "/issues",
                    vec![
                        ("closed_after", "2026-01-01T00:00:00Z".to_string()),
                        ("closed_before", "2026-01-10T00:00:00Z".to_string()),
                    ],
                ),
            ];
            let read_all = || async {
                let mut bodies = Vec::new();
                for (path, params) in &reads {
                    let mut request = f.server.get(path);
                    for (key, value) in params {
                        request = request.add_query_param(key, value);
                    }
                    let mut body: serde_json::Value = request.await.json();
                    // The repository's size, which the response states apart from its scope.
                    body.as_object_mut().unwrap().remove("total");
                    bodies.push(body);
                }
                bodies
            };
            let builds = || {
                f.cache
                    .index_builds
                    .load(std::sync::atomic::Ordering::Relaxed)
            };
            let touched = || f.cache.touched.load(std::sync::atomic::Ordering::Relaxed);
            let cold = read_all().await;
            assert_eq!(builds(), 1, "one index per capture");
            let before = touched();
            let warm = read_all().await;
            assert_eq!(builds(), 1, "a warm read builds no index");
            assert_eq!(warm, cold);
            answers.push((warm, touched() - before));
        }
        assert_eq!(
            answers[0], answers[1],
            "same answers, same records looked up"
        );
    }

    /// An open scope's container lists only its selected children and edges,
    /// so closed siblings under the same container add nothing a warm read
    /// examines.
    #[tokio::test]
    async fn test_open_graph_on_a_warm_capture_examines_the_same_entries_whatever_closed_siblings_it_has(
    ) {
        let mut answers = Vec::new();
        for siblings in [1u128, 200] {
            let executor = memory_executor_declaring(
                InMemoryStorage::new(),
                MemoryDeclarations {
                    config: Some(&taxonomy_config()),
                    ..MemoryDeclarations::default()
                },
            );
            let taxonomy = jit::test_taxonomy::test_taxonomy();
            let seed = |n: u128, level: u8, state: IssueState, deps: Vec<IssueId>| {
                let mut issue = Issue::draft(
                    jit::test_utils::issue_id(n),
                    format!("Issue {n}"),
                    String::new(),
                );
                issue.labels = vec![format!("type:{}", taxonomy.type_at_level(level))];
                issue.state = state;
                issue.dependencies = deps;
                jit::test_harness::seed_memory_issue(executor.storage(), &issue);
                issue.id
            };
            let open = seed(1, 4, IssueState::Ready, vec![]);
            let closed: Vec<IssueId> = (0..siblings)
                .map(|k| seed(100 + k, 4, IssueState::Done, vec![]))
                .collect();
            seed(
                2,
                2,
                IssueState::InProgress,
                std::iter::once(open).chain(closed).collect(),
            );
            let (server, cache) = test_app_with_cache(executor);
            let read = || async {
                let mut body: serde_json::Value = server
                    .get("/graph")
                    .add_query_param("scope", "open")
                    .await
                    .json();
                // The repository's size and the closed count, which state the history by design.
                body.as_object_mut().unwrap().remove("total");
                for node in body["nodes"].as_array_mut().unwrap() {
                    node.as_object_mut().unwrap().remove("closed_dependencies");
                }
                body
            };
            let touched = || cache.touched.load(std::sync::atomic::Ordering::Relaxed);
            read().await;
            let before = touched();
            let warm = read().await;
            answers.push((warm, touched() - before));
        }
        assert_eq!(answers[0], answers[1]);
    }

    /// A subtree list holds the subtree's own records; the container above it
    /// appears only among the nodes that place them.
    #[tokio::test]
    async fn test_list_issues_under_a_container_lists_its_members_and_places_them_by_their_ancestors(
    ) {
        let executor = memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        );
        let taxonomy = jit::test_taxonomy::test_taxonomy();
        let seed = |n: u128, level: u8, deps: Vec<IssueId>| {
            let mut issue = Issue::draft(
                jit::test_utils::issue_id(n),
                format!("Issue {n}"),
                String::new(),
            );
            issue.labels = vec![format!("type:{}", taxonomy.type_at_level(level))];
            issue.dependencies = deps;
            jit::test_harness::seed_memory_issue(executor.storage(), &issue);
            issue.id
        };
        let leaf = seed(1, 4, vec![]);
        let inner = seed(2, 2, vec![leaf.clone()]);
        let outer = seed(3, 1, vec![inner.clone()]);
        let server = test_app(executor);
        let body: serde_json::Value = server
            .get("/issues")
            .add_query_param("under", inner.as_str())
            .await
            .json();
        let listed: std::collections::BTreeSet<String> = issue_list_body(&body)
            .iter()
            .map(|issue| issue["id"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(listed, ids(&[&inner, &leaf]));
        assert_eq!(node_ids(&body), ids(&[&outer, &inner, &leaf]));
    }

    /// Each graph scope selects its own part of the graph with the ancestors
    /// of what it selects, and that part does not grow with closed history
    /// outside it.
    #[tokio::test]
    async fn test_get_graph_scopes_select_their_part_and_ignore_closed_history_outside_it() {
        for history in [0, 5] {
            let f = scoped_fixture(history);
            let open: serde_json::Value = f
                .server
                .get("/graph")
                .add_query_param("scope", "open")
                .await
                .json();
            let around: serde_json::Value = f
                .server
                .get("/graph")
                .add_query_param("scope", "around")
                .add_query_param("id", f.open.short_id())
                .await
                .json();
            let under: serde_json::Value = f
                .server
                .get("/graph")
                .add_query_param("scope", "under")
                .add_query_param("id", f.container.as_str())
                .await
                .json();

            assert_eq!(node_ids(&open), ids(&[&f.container, &f.open, &f.dependent]));
            assert_eq!(open["count"], 3);
            let container = open["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|node| node["id"] == f.container.as_str())
                .unwrap();
            assert_eq!(container["closed_dependencies"], 1);
            assert_eq!(container["children"], serde_json::json!([f.open]));
            assert_eq!(open["total"], 4 + 3 * history as u64);
            assert!(open["edges"].as_array().unwrap().iter().all(|edge| {
                let selected = node_ids(&open);
                selected.contains(edge["from"].as_str().unwrap())
                    && selected.contains(edge["to"].as_str().unwrap())
            }));
            assert_eq!(
                node_ids(&around),
                ids(&[&f.container, &f.open, &f.dependent])
            );
            assert_eq!(node_ids(&under), ids(&[&f.container, &f.open, &f.closed]));
        }
    }

    #[tokio::test]
    async fn test_get_graph_refuses_a_scope_without_an_issue_and_answers_404_for_an_unknown_one() {
        let f = scoped_fixture(0);

        f.server
            .get("/graph")
            .add_query_param("scope", "under")
            .await
            .assert_status(StatusCode::BAD_REQUEST);
        f.server
            .get("/graph")
            .add_query_param("scope", "around")
            .add_query_param("id", "ffffffff")
            .await
            .assert_status(StatusCode::NOT_FOUND);
    }

    /// `under` lists a subtree's records and a completion range lists the
    /// records completed in it, neither growing with closed history outside.
    #[tokio::test]
    async fn test_list_issues_narrows_to_a_subtree_or_a_completion_range() {
        for history in [0, 5] {
            let f = scoped_fixture(history);
            let listed = |response: axum_test::TestResponse| -> std::collections::BTreeSet<String> {
                issue_list(response)
                    .iter()
                    .map(|issue| issue["id"].as_str().unwrap().to_string())
                    .collect()
            };

            let under = listed(
                f.server
                    .get("/issues")
                    .add_query_param("under", f.container.as_str())
                    .await,
            );
            let range = listed(
                f.server
                    .get("/issues")
                    .add_query_param("closed_after", "2026-01-01T00:00:00Z")
                    .add_query_param("closed_before", "2026-01-10T00:00:00Z")
                    .await,
            );

            assert_eq!(under, ids(&[&f.container, &f.open, &f.closed]));
            assert_eq!(range, ids(&[&f.closed]));
            let placed: serde_json::Value = f
                .server
                .get("/issues")
                .add_query_param("closed_after", "2026-01-01T00:00:00Z")
                .add_query_param("closed_before", "2026-01-10T00:00:00Z")
                .await
                .json();
            assert_eq!(node_ids(&placed), ids(&[&f.closed, &f.container]));
            let brief = issue_list(
                f.server
                    .get("/issues")
                    .add_query_param("under", f.container.as_str())
                    .add_query_param("brief", "true")
                    .await,
            );
            assert!(brief.iter().all(|issue| {
                issue
                    .as_object()
                    .unwrap()
                    .keys()
                    .all(|key| BRIEF_FIELDS.contains(&key.as_str()))
            }));
            let brief_nodes: serde_json::Value = f
                .server
                .get("/issues")
                .add_query_param("under", f.container.as_str())
                .add_query_param("brief", "true")
                .await
                .json();
            assert!(brief_nodes["nodes"].as_array().unwrap().iter().all(|node| {
                node.as_object()
                    .unwrap()
                    .keys()
                    .all(|key| BRIEF_NODE_FIELDS.contains(&key.as_str()))
            }));
            assert!(brief.iter().all(|issue| issue.get("id").is_some()));
        }
        scoped_fixture(0)
            .server
            .get("/issues")
            .add_query_param("closed_after", "2026-01-01T00:00:00Z")
            .await
            .assert_status(StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_get_completions_counts_first_completions_per_day() {
        let f = scoped_fixture(2);

        let body: serde_json::Value = f.server.get("/completions").await.json();

        assert_eq!(
            body,
            serde_json::json!({"count": 3, "days": [
                {"day": "2026-01-02", "count": 1},
                {"day": "2026-01-20", "count": 4},
                {"day": "2026-01-21", "count": 2},
            ]})
        );
    }

    /// An event page carries the graph nodes of the issues its events name,
    /// with their ancestors, and no others.
    #[tokio::test]
    async fn test_list_events_carries_the_named_issues_and_their_ancestors_as_nodes() {
        let executor = memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        );
        let taxonomy = jit::test_taxonomy::test_taxonomy();
        let new = |title: &str, level: u8| {
            executor
                .issues()
                .create_issue(
                    title.to_string(),
                    String::new(),
                    Priority::Normal,
                    vec![],
                    vec![format!("type:{}", taxonomy.type_at_level(level))],
                    None,
                    None,
                    None,
                    false,
                )
                .unwrap()
                .issue
                .id
        };
        let unnamed = new("Older", 4);
        let container = new("Container", 2);
        let leaf = new("Leaf", 4);
        add_reducing_edge(&executor, &container, &leaf).unwrap();
        let server = test_app(executor);

        let newest: serde_json::Value = server
            .get("/events")
            .add_query_param("limit", "1")
            .await
            .json();

        let named = newest["events"][0]["issue_id"]
            .as_str()
            .unwrap()
            .to_string();
        assert_eq!(named, container.to_string());
        assert_eq!(node_ids(&newest), ids(&[&container]));
        let all: serde_json::Value = server.get("/events").await.json();
        assert_eq!(node_ids(&all), ids(&[&container, &leaf, &unnamed]));
    }

    #[tokio::test]
    async fn test_list_events_pages_the_core_event_log_and_refuses_a_bad_cursor() {
        let harness = item_harness();
        harness.create_issue_with_desc("Second", "");
        let head = harness.executor.events().page(1, None).unwrap();
        let older = harness.executor.events().page(1, head.next).unwrap();
        let server = test_app(harness.executor);

        let first = server.get("/events").add_query_param("limit", "1").await;
        let body: serde_json::Value = first.json();
        let second = server
            .get("/events")
            .add_query_param("limit", "1")
            .add_query_param("before", body["next"].to_string())
            .await;
        let refused =
            ["x", "1"].map(|cursor| server.get("/events").add_query_param("before", cursor));

        first.assert_status_ok();
        assert_eq!(body["count"], 1);
        assert_eq!(body["events"], serde_json::to_value(&head.events).unwrap());
        assert_eq!(body["next"], serde_json::to_value(head.next).unwrap());
        assert_eq!(
            second.json::<serde_json::Value>()["events"],
            serde_json::to_value(&older.events).unwrap()
        );
        for response in refused {
            response.await.assert_status(StatusCode::BAD_REQUEST);
        }
    }

    #[tokio::test]
    async fn test_get_item_kinds_serves_each_declared_kind_with_scope_and_link_namespaces() {
        let harness = item_harness();
        let declared = harness.executor.items().kinds().unwrap();
        assert!(!declared.is_empty());
        let server = test_app(harness.executor);

        let response = server.get("/config/item-kinds").await;

        response.assert_status_ok();
        let served: ItemKindsResponse = response.json();
        assert_eq!(served.count, declared.len());
        assert_eq!(served.item_kinds.len(), declared.len());
        served
            .item_kinds
            .iter()
            .zip(&declared)
            .for_each(|(info, kind)| {
                assert_eq!(info.name, kind.name());
                assert_eq!(info.scope, kind.kind_scope());
                assert_eq!(info.link_namespaces, kind.link_namespaces());
                assert_eq!(info.source.is_some(), kind.kind_scope().is_project());
            });
    }

    #[tokio::test]
    async fn test_get_namespaces_exposes_taxonomy_only() {
        // A file-backed storage with a config.toml carrying the taxonomy keys,
        // so the response contract (mirror of CLI config show --json) stays
        // protected against drift.
        let (_temp, executor) = setup_test_repo_with_config(
            r#"
[namespaces.type]
description = "Issue type"
unique = true

[namespaces.milestone]
description = "Release"
unique = false
"#,
        )
        .unwrap();
        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();

        let response = server.get("/config/namespaces").await;
        response.assert_status_ok();
        let data: NamespacesResponse = response.json();

        let type_ns = data.namespaces.get("type").expect("type namespace");
        assert_eq!(type_ns.description, "Issue type");
        assert!(type_ns.unique);

        let ms_ns = data
            .namespaces
            .get("milestone")
            .expect("milestone namespace");
        assert_eq!(ms_ns.description, "Release");
        assert!(!ms_ns.unique);
    }

    #[tokio::test]
    async fn test_get_document_by_path_missing_param() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server.get("/documents").await;
        assert!(response.status_code() != StatusCode::OK);
    }

    #[tokio::test]
    async fn test_get_document_by_path_nonexistent() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server.get("/documents?path=nonexistent.md").await;
        assert_eq!(
            response.status_code(),
            status_of_error(PathReadError::NotFound(String::new()))
        );
    }

    #[tokio::test]
    async fn test_get_document_by_path_success() {
        use std::fs;

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();

        let doc_rel = "docs/readme.md";
        let doc_content = "# Fixture document\n\nSome content.";
        let doc_abs = temp.path().join(doc_rel);
        fs::create_dir_all(doc_abs.parent().unwrap()).unwrap();
        fs::write(&doc_abs, doc_content).unwrap();

        let tracker = Arc::new(ChangeTracker::new(16));

        Box::leak(Box::new(temp));

        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();

        // Embedding `?key=val` directly in the URL string causes axum-test to
        // percent-encode the `?`, which breaks route matching.
        let response = server
            .get("/documents")
            .add_query_param("path", doc_rel)
            .await;

        response.assert_status_ok();

        let body: serde_json::Value =
            serde_json::from_slice(response.as_bytes()).expect("valid JSON body");
        assert_eq!(
            body["content"].as_str().unwrap(),
            doc_content,
            "response content field must match fixture file"
        );
        let expected_ct = infer_content_type(doc_rel);
        assert_eq!(
            body["content_type"].as_str().unwrap(),
            expected_ct,
            "response content_type field must match infer_content_type"
        );
    }

    #[test]
    fn test_infer_content_type_html() {
        assert_eq!(infer_content_type("foo/bar.html"), "text/html");
        assert_eq!(infer_content_type("index.htm"), "text/html");
    }

    #[test]
    fn test_infer_content_type_other_extensions() {
        assert_eq!(infer_content_type("doc.md"), "text/markdown");
        assert_eq!(infer_content_type("data.csv"), "text/csv");
        assert_eq!(infer_content_type("data.json"), "application/json");
        assert_eq!(infer_content_type("style.css"), "text/css");
        assert_eq!(infer_content_type("app.js"), "text/javascript");
        assert_eq!(infer_content_type("logo.svg"), "image/svg+xml");
        assert_eq!(infer_content_type("photo.png"), "image/png");
        assert_eq!(infer_content_type("photo.jpg"), "image/jpeg");
        assert_eq!(infer_content_type("photo.jpeg"), "image/jpeg");
        assert_eq!(infer_content_type("readme.txt"), "text/plain");
    }

    #[test]
    fn test_infer_content_type_jsonl_is_application_jsonl() {
        assert_eq!(infer_content_type(".jit/events.jsonl"), "application/jsonl");
        assert_eq!(
            infer_content_type("evidence/RUN.JSONL"),
            "application/jsonl"
        );
    }

    #[test]
    fn test_infer_content_type_unknown_binary_extension_uses_octet_stream() {
        assert_eq!(
            infer_content_type("artifacts/model.unknown-binary-type"),
            "application/octet-stream"
        );
    }

    const HTML_DOC: &str = "slide.html";

    fn link_html_document(
        worktree: &std::path::Path,
        executor: &CommandExecutor<JsonFileStorage>,
    ) -> IssueId {
        use jit::domain::Priority;

        let id = executor
            .issues()
            .create_issue(
                "Test issue".to_string(),
                "desc".to_string(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;
        std::fs::write(worktree.join(HTML_DOC), "<html><body>hello</body></html>").unwrap();
        executor
            .documents()
            .add_document_reference(&id, HTML_DOC, None, None, None)
            .unwrap();
        id
    }

    async fn search_hits(server: &axum_test::TestServer, query: &str) -> Vec<SearchResult> {
        let response = server.get("/search").add_query_param("q", query).await;
        assert_eq!(
            response.status_code(),
            StatusCode::OK,
            "{}",
            response.text()
        );
        response.json::<SearchResponse>().results
    }

    #[tokio::test]
    async fn test_search_options_apply_to_issue_fields_and_linked_documents() {
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        let id = link_html_document(temp.path(), &executor);
        let issue_path = format!(".jit/issues/{id}.json");
        executor
            .documents()
            .add_document_reference(&id, &issue_path, None, None, None)
            .unwrap();
        let server = test_app(executor);
        let response = server
            .get("/search")
            .add_query_param("q", "^Test iss.e$")
            .add_query_param("regex", "true")
            .add_query_param("case_sensitive", "true")
            .await;
        response.assert_status_ok();
        let hits = response.json::<SearchResponse>().results;
        assert!(hits.iter().any(|hit| hit.issue_id.as_ref() == Some(&id)));
        let response = server
            .get("/search")
            .add_query_param("q", "^test iss.e$")
            .add_query_param("regex", "true")
            .add_query_param("case_sensitive", "true")
            .await;
        assert!(response.json::<SearchResponse>().results.is_empty());
        let response = server
            .get("/search")
            .add_query_param("q", "h.llo")
            .add_query_param("regex", "true")
            .await;
        assert!(response
            .json::<SearchResponse>()
            .results
            .iter()
            .any(|hit| hit.path.ends_with(HTML_DOC)));
        assert!(search_hits(&server, "enforce_leases").await.is_empty());
        assert!(search_hits(&server, "normal").await.is_empty());
        assert!(search_hits(&server, "desc")
            .await
            .iter()
            .any(|hit| hit.issue_id.as_ref() == Some(&id)));
    }

    #[tokio::test]
    async fn test_search_linked_document_match_path_loads_through_issue_document_content_route() {
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        let id = link_html_document(temp.path(), &executor);
        let doc_rel = "notes/plan.md";
        let doc_content = "linked-needle\n";
        std::fs::create_dir_all(temp.path().join("notes")).unwrap();
        std::fs::write(temp.path().join(doc_rel), doc_content).unwrap();
        executor
            .documents()
            .add_document_reference(&id, doc_rel, None, None, None)
            .unwrap();
        let server = test_app(executor);
        let hits = search_hits(&server, "linked-needle").await;
        let hit = hits.first().expect("linked document match");
        let url = format!(
            "/issues/{id}/documents/{}/content",
            percent_encode_segment(&hit.path)
        );
        let response = server.get(&url).await;
        response.assert_status_ok();
        let body: serde_json::Value = response.json();
        assert_eq!(body["content"].as_str(), Some(doc_content));
    }

    #[tokio::test]
    async fn test_search_without_linked_documents_does_not_search_worktree() {
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        std::fs::write(temp.path().join("unlinked.md"), "unlinked-needle").unwrap();
        let server = test_app(executor);
        assert!(search_hits(&server, "unlinked-needle").await.is_empty());
    }

    #[tokio::test]
    async fn test_search_nested_data_root_returns_issue_record_match() {
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        let id = link_html_document(temp.path(), &executor);
        let server = test_app(executor);
        let hits = search_hits(&server, "Test issue").await;
        assert!(
            hits.iter().any(|hit| hit.issue_id.as_ref() == Some(&id)),
            "{hits:?}"
        );
    }

    #[tokio::test]
    async fn test_search_nested_data_root_keeps_linked_documents_and_excludes_other_files() {
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        let _id = link_html_document(temp.path(), &executor);
        let server = test_app(executor);
        let doc = HTML_DOC;
        let hits = search_hits(&server, "hello").await;
        assert!(hits.iter().any(|hit| hit.path.ends_with(&doc)), "{hits:?}");
        assert!(search_hits(&server, "enforce_leases").await.is_empty());
    }

    #[tokio::test]
    async fn test_get_document_raw_html_returns_200_with_correct_content_type() {
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        let id = link_html_document(temp.path(), &executor);
        let server = test_app(executor);
        let path = HTML_DOC;
        let url = format!("/issues/{}/documents/{}/raw", id, path);
        let response = server.get(&url).await;
        response.assert_status_ok();
        let ct = response
            .headers()
            .get("content-type")
            .expect("content-type header")
            .to_str()
            .unwrap();
        assert!(ct.starts_with("text/html"), "expected text/html, got {ct}");
    }

    #[tokio::test]
    async fn test_get_document_raw_html_injects_base_tag() {
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        let id = link_html_document(temp.path(), &executor);
        let server = test_app(executor);
        let path = HTML_DOC;
        let url = format!("/issues/{}/documents/{}/raw", id, path);
        let response = server.get(&url).await;
        response.assert_status_ok();
        let body = response.text();
        assert_eq!(
            body,
            r#"<html><base href="/api/raw/"><body>hello</body></html>"#
        );
    }

    #[tokio::test]
    async fn test_get_document_raw_has_csp_header() {
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        let id = link_html_document(temp.path(), &executor);
        let server = test_app(executor);
        let path = HTML_DOC;
        let url = format!("/issues/{}/documents/{}/raw", id, path);
        let response = server.get(&url).await;
        response.assert_status_ok();
        let csp = response
            .headers()
            .get("content-security-policy")
            .expect("CSP header must be present")
            .to_str()
            .unwrap();
        assert_eq!(csp, HTML_CSP_HEADER);
        let sandbox = csp
            .split(';')
            .map(str::trim)
            .find(|directive| directive.starts_with("sandbox"))
            .expect("raw HTML is sandboxed");
        assert!(!sandbox.contains("allow-same-origin"), "{sandbox}");
    }

    #[tokio::test]
    async fn test_get_document_raw_not_found_when_path_not_linked() {
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        let id = link_html_document(temp.path(), &executor);
        let server = test_app(executor);
        let _path = HTML_DOC;
        let url = format!("/issues/{}/documents/nonexistent.html/raw", id);
        let response = server.get(&url).await;
        assert_eq!(
            response.status_code(),
            status_of_error(PathReadError::NotFound(String::new()))
        );
    }

    #[tokio::test]
    async fn test_get_document_raw_returns_byte_faithful_for_non_utf8() {
        use jit::domain::Priority;
        use std::fs;

        let binary_fixture: &[u8] = b"\xff\xfe\xfd\xfc";

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();

        let id = executor
            .issues()
            .create_issue(
                "Binary test".to_string(),
                "desc".to_string(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;

        let doc_rel = "artifact.dat";
        let doc_abs = temp.path().join(doc_rel);
        fs::write(&doc_abs, binary_fixture).unwrap();

        executor
            .documents()
            .add_document_reference(&id, doc_rel, None, None, None)
            .unwrap();

        Box::leak(Box::new(temp));

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();

        let url = format!("/issues/{}/documents/{}/raw", id, doc_rel);
        let response = server.get(&url).await;
        response.assert_status_ok();

        let body_bytes = response.as_bytes().to_vec();
        assert_eq!(
            body_bytes, binary_fixture,
            "raw endpoint must return byte-identical content for non-UTF-8 artifacts"
        );
        assert_eq!(
            response
                .headers()
                .get(axum::http::header::CONTENT_TYPE)
                .unwrap(),
            "application/octet-stream"
        );
    }

    #[tokio::test]
    async fn test_get_document_raw_by_path_html_returns_correct_content_type() {
        use std::fs;

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();

        let doc_rel = "slide.html";
        let html_body = "<p>test</p>";
        fs::write(temp.path().join(doc_rel), html_body).unwrap();

        Box::leak(Box::new(temp));

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();
        let response = server
            .get("/documents/raw")
            .add_query_param("path", doc_rel)
            .await;
        response.assert_status_ok();
        let ct = response
            .headers()
            .get("content-type")
            .expect("content-type header")
            .to_str()
            .unwrap();
        assert!(ct.starts_with("text/html"), "expected text/html, got {ct}");
        let csp = response
            .headers()
            .get("content-security-policy")
            .expect("CSP header must be present")
            .to_str()
            .unwrap();
        assert_eq!(
            csp, HTML_CSP_HEADER,
            "CSP header must match specified policy"
        );
        // Verify exact body bytes are returned unchanged.
        assert_eq!(response.text(), html_body);
    }

    #[tokio::test]
    async fn test_get_document_raw_by_path_not_found() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server
            .get("/documents/raw")
            .add_query_param("path", "no_such_file.html")
            .await;
        assert_eq!(
            response.status_code(),
            status_of_error(PathReadError::NotFound(String::new()))
        );
    }

    #[tokio::test]
    async fn test_get_document_by_path_not_found_returns_404() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server
            .get("/documents")
            .add_query_param("path", "does_not_exist.md")
            .await;
        assert_eq!(
            response.status_code(),
            status_of_error(PathReadError::NotFound(String::new()))
        );
    }

    #[tokio::test]
    async fn test_get_document_raw_by_path_returns_404_for_missing() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server
            .get("/documents/raw")
            .add_query_param("path", "does_not_exist.bin")
            .await;
        assert_eq!(
            response.status_code(),
            status_of_error(PathReadError::NotFound(String::new()))
        );
    }

    #[tokio::test]
    async fn test_get_document_by_path_rejects_directory() {
        use std::fs;

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();

        let dir_rel = "not-a-file";
        fs::create_dir_all(temp.path().join(dir_rel)).unwrap();

        Box::leak(Box::new(temp));

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();

        let response = server
            .get("/documents")
            .add_query_param("path", dir_rel)
            .await;
        assert_eq!(
            response.status_code(),
            status_of_error(PathReadError::InvalidPath(String::new()))
        );
    }

    #[tokio::test]
    async fn test_get_document_raw_by_path_rejects_directory() {
        use std::fs;

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();

        let dir_rel = "also-not-a-file";
        fs::create_dir_all(temp.path().join(dir_rel)).unwrap();

        Box::leak(Box::new(temp));

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();

        let response = server
            .get("/documents/raw")
            .add_query_param("path", dir_rel)
            .await;
        assert_eq!(
            response.status_code(),
            status_of_error(PathReadError::InvalidPath(String::new()))
        );
    }

    #[tokio::test]
    async fn test_get_document_content_rejects_directory() {
        use jit::domain::Priority;
        use std::fs;

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();

        let dir_path = temp.path().join("broken-doc");
        fs::create_dir_all(&dir_path).unwrap();
        let doc_rel = "broken-doc";

        let id = executor
            .issues()
            .create_issue(
                "IO error test".to_string(),
                "desc".to_string(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;

        executor
            .documents()
            .add_document_reference(&id, doc_rel, None, None, None)
            .unwrap();

        Box::leak(Box::new(temp));

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();

        let encoded = percent_encode_segment(doc_rel);
        let url = format!("/issues/{}/documents/{}/content", id, encoded);
        let response = server.get(&url).await;
        assert_eq!(
            response.status_code(),
            status_of_error(PathReadError::InvalidPath(String::new()))
        );
    }

    #[tokio::test]
    async fn test_every_issue_surface_reports_the_same_documents() {
        use jit::declarations::{GateChecker, GateMode};
        use jit::domain::Priority;
        use std::collections::HashMap;

        let (temp, executor) = setup_test_repo_with_config("").unwrap();
        let id = executor
            .issues()
            .create_issue(
                "Documents on every surface".to_string(),
                "desc".to_string(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;
        let directory = executor
            .documents()
            .resolve_issue_document_directory(&id)
            .unwrap()
            .directory;
        let derived = format!("{directory}/plan.md");
        std::fs::create_dir_all(temp.path().join(&directory)).unwrap();
        std::fs::write(temp.path().join(&derived), "plan\n").unwrap();
        executor
            .documents()
            .add_document_reference(&id, "linked.md", None, Some("Linked"), Some("design"))
            .unwrap();
        let observed = temp.path().join("observed-issue-docs.json");
        let gate_key = "docs-gate".parse().unwrap();
        jit::test_harness::declare_gate(
            &executor,
            &gate_key,
            "Docs",
            GateMode::Auto,
            Some(GateChecker::Exec {
                command: format!("printf '%s' \"$JIT_ISSUE_DOCS\" > {}", observed.display()),
                timeout_seconds: 10,
                working_dir: None,
                env: HashMap::new(),
                pass_context: false,
                prompt: None,
                prompt_file: None,
            }),
        );
        executor.gates().add_gate(&id, &gate_key).unwrap();
        executor.gates().check_gate(&id, &gate_key).unwrap();

        let listed_by_doc_list =
            serde_json::to_value(executor.documents().list_document_references(&id).unwrap())
                .unwrap();
        let shown = executor
            .issues()
            .show_response(executor.issues().show_issue(&id).unwrap())
            .unwrap();
        let state = AppState {
            executor: Arc::new(executor),
            tracker: Arc::new(ChangeTracker::new(16)),
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();
        let single: serde_json::Value = server.get(&format!("/issues/{id}")).await.json();
        let listed: serde_json::Value = server.get("/issues").await.json();

        let entries = |documents: &serde_json::Value| {
            documents
                .as_array()
                .unwrap()
                .iter()
                .map(|document| {
                    (
                        document["path"].as_str().unwrap().to_string(),
                        document["doc_type"].as_str().map(str::to_string),
                        document["label"].as_str().map(str::to_string),
                    )
                })
                .collect::<std::collections::BTreeSet<_>>()
        };
        let expected = entries(&listed_by_doc_list["documents"]);
        assert!(expected.contains(&(derived, None, None)));
        assert!(expected.contains(&(
            "linked.md".to_string(),
            Some("design".to_string()),
            Some("Linked".to_string())
        )));
        let received: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(observed).unwrap()).unwrap();
        for (surface, documents) in [
            (
                "issue show",
                serde_json::to_value(&shown.documents).unwrap(),
            ),
            ("GET /issues/:id", single["documents"].clone()),
            ("GET /issues", listed["issues"][0]["documents"].clone()),
            ("JIT_ISSUE_DOCS", received),
        ] {
            assert_eq!(entries(&documents), expected, "{surface}");
        }
        let origins = |documents: &serde_json::Value| {
            documents
                .as_array()
                .unwrap()
                .iter()
                .map(|document| (document["path"].to_string(), document["origin"].to_string()))
                .collect::<std::collections::BTreeSet<_>>()
        };
        for documents in [&single["documents"], &listed["issues"][0]["documents"]] {
            assert_eq!(
                origins(documents),
                origins(&listed_by_doc_list["documents"])
            );
        }
    }

    #[tokio::test]
    async fn test_document_reads_serve_an_owned_document_without_a_reference() {
        use jit::domain::Priority;
        use std::fs;
        use std::process::Command;

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        jit::test_cli::init_git_repository(temp.path()).unwrap();
        let paths = jit::storage::WorktreePaths::detect_for_data_root(
            executor.storage().root(),
            temp.path(),
        )
        .unwrap();
        let executor = executor.with_worktree_paths(paths);
        let git = |args: &[&str]| {
            let status = Command::new("git")
                .current_dir(temp.path())
                .args(args)
                .status()
                .unwrap();
            assert!(status.success(), "git {args:?}");
        };
        let id = executor
            .issues()
            .create_issue(
                "Derived document reads".to_string(),
                "desc".to_string(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;
        let directory = executor
            .documents()
            .resolve_issue_document_directory(&id)
            .unwrap()
            .directory;
        let doc_rel = format!("{directory}/plan.md");
        let doc_path = temp.path().join(&doc_rel);
        fs::create_dir_all(doc_path.parent().unwrap()).unwrap();
        ["first\n", "second\n"].iter().for_each(|content| {
            fs::write(&doc_path, content).unwrap();
            git(&["add", doc_rel.as_str()]);
            git(&["commit", "-qm", content.trim()]);
        });

        assert!(executor
            .documents()
            .get_issue_document_paths()
            .unwrap()
            .contains(&doc_rel));
        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();
        let base = format!(
            "/issues/{id}/documents/{}",
            percent_encode_segment(&doc_rel)
        );

        for route in ["content", "raw", "history"] {
            server
                .get(&format!("{base}/{route}"))
                .await
                .assert_status_ok();
        }
        let history: serde_json::Value = server.get(&format!("{base}/history")).await.json();
        assert_eq!(history["commits"].as_array().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn test_search_reaches_an_owned_document_of_a_relocated_store() {
        use jit::domain::Priority;

        let code = tempfile::tempdir().unwrap();
        let store = tempfile::tempdir().unwrap();
        let layout = jit::storage::discover_repository_layout(code.path(), store.path()).unwrap();
        let executor =
            CommandExecutor::new(jit::storage::JsonFileStorage::new(store.path()).unwrap())
                .with_invocation_dir(code.path())
                .with_layout(layout)
                .unwrap();
        executor
            .profiles()
            .initialize_fresh_repository(code.path(), None)
            .unwrap();
        let id = executor
            .issues()
            .create_issue(
                "Relocated".to_string(),
                String::new(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;
        let directory = executor
            .documents()
            .resolve_issue_document_directory(&id)
            .unwrap();
        std::fs::create_dir_all(&directory.path).unwrap();
        std::fs::write(directory.path.join("plan.md"), "needle\n").unwrap();

        let found: serde_json::Value = test_app(executor)
            .get("/search")
            .add_query_param("q", "needle")
            .await
            .json();
        let plan = format!("{}/plan.md", directory.directory);
        assert!(
            found["results"]
                .as_array()
                .unwrap()
                .iter()
                .any(|result| result["path"] == plan.as_str()),
            "{found}"
        );
    }

    #[tokio::test]
    async fn test_get_document_content_csv_returns_text_csv() {
        use jit::domain::Priority;
        use std::fs;

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();

        let doc_rel = "bench/results.csv";
        let doc_content = "prime,n,kernel\n31,1024,C\n";
        let doc_path = temp.path().join(doc_rel);
        fs::create_dir_all(doc_path.parent().unwrap()).unwrap();
        fs::write(&doc_path, doc_content).unwrap();

        let id = executor
            .issues()
            .create_issue(
                "CSV content test".to_string(),
                "desc".to_string(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;
        executor
            .documents()
            .add_document_reference(&id, doc_rel, None, None, None)
            .unwrap();

        Box::leak(Box::new(temp));

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();

        let encoded = percent_encode_segment(doc_rel);
        let url = format!("/issues/{}/documents/{}/content", id, encoded);
        let response = server.get(&url).await;
        response.assert_status_ok();

        let body: serde_json::Value =
            serde_json::from_slice(response.as_bytes()).expect("valid JSON body");
        assert_eq!(body["content"].as_str().unwrap(), doc_content);
        assert_eq!(body["content_type"].as_str().unwrap(), "text/csv");
    }

    #[tokio::test]
    async fn test_get_document_raw_rejects_directory() {
        use jit::domain::Priority;
        use std::fs;

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();

        let dir_path = temp.path().join("broken-raw-doc");
        fs::create_dir_all(&dir_path).unwrap();
        let doc_rel = "broken-raw-doc";

        let id = executor
            .issues()
            .create_issue(
                "IO error raw test".to_string(),
                "desc".to_string(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;

        executor
            .documents()
            .add_document_reference(&id, doc_rel, None, None, None)
            .unwrap();

        Box::leak(Box::new(temp));

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();

        let url = format!("/issues/{}/documents/{}/raw", id, doc_rel);
        let response = server.get(&url).await;
        assert_eq!(
            response.status_code(),
            status_of_error(PathReadError::InvalidPath(String::new()))
        );
    }

    #[tokio::test]
    async fn test_get_document_by_path_csv_returns_text_csv() {
        use std::fs;

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();

        let doc_rel = "bench/results.csv";
        let doc_content = "prime,n,kernel\n7,256,F\n";
        let doc_path = temp.path().join(doc_rel);
        fs::create_dir_all(doc_path.parent().unwrap()).unwrap();
        fs::write(&doc_path, doc_content).unwrap();

        Box::leak(Box::new(temp));

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();

        let response = server
            .get("/documents")
            .add_query_param("path", doc_rel)
            .await;
        response.assert_status_ok();

        let body: serde_json::Value =
            serde_json::from_slice(response.as_bytes()).expect("valid JSON body");
        assert_eq!(body["content"].as_str().unwrap(), doc_content);
        assert_eq!(body["content_type"].as_str().unwrap(), "text/csv");
    }

    #[test]
    fn test_inject_base_href_after_head() {
        let html = "<html><head></head><body></body></html>";
        let result = inject_base_href(html, "/api/raw/docs/presentations/");
        assert_eq!(
            result,
            r#"<html><head><base href="/api/raw/docs/presentations/"></head><body></body></html>"#
        );
    }

    #[test]
    fn test_inject_base_href_after_head_with_attrs() {
        let html = r#"<html><head lang="en" class="x"></head><body></body></html>"#;
        let result = inject_base_href(html, "/api/raw/docs/");
        assert!(
            result.contains(r#"<base href="/api/raw/docs/">"#),
            "base tag not found in: {result}"
        );
        let head_close = html.find('>').unwrap() + 1;
        let head_tag_end = html.find("</head").unwrap();
        let head_open_end = html[..head_tag_end].rfind('>').unwrap();
        assert!(
            result[head_open_end + 1..].starts_with(r#"<base href="/api/raw/docs/">"#),
            "base tag must follow immediately after opening <head> close: {result}"
        );
        let _ = head_close;
    }

    #[test]
    fn test_inject_base_href_case_insensitive() {
        for head_tag in &["<HEAD>", "<Head>"] {
            let html = format!("<html>{head_tag}</HEAD><body></body></html>");
            let result = inject_base_href(&html, "/api/raw/");
            assert!(
                result.contains(r#"<base href="/api/raw/">"#),
                "case-insensitive HEAD not handled for {head_tag}: {result}"
            );
        }
    }

    #[test]
    fn test_inject_base_href_skips_when_base_exists() {
        let html = r#"<html><head><base href="https://example.com/"></head><body></body></html>"#;
        let result = inject_base_href(html, "/api/raw/");
        assert_eq!(result, html);
    }

    #[test]
    fn test_inject_base_href_injects_when_base_only_in_script() {
        let html =
            r#"<html><head><script>var s = "<base href='x'>";</script></head><body></body></html>"#;
        let result = inject_base_href(html, "/api/raw/");
        assert!(
            result.contains(r#"<base href="/api/raw/">"#),
            "<base> inside script must not block injection; got: {result}"
        );
    }

    #[test]
    fn test_inject_base_href_injects_when_base_only_in_comment() {
        let html = "<html><head><!-- <base href='x'> --></head><body></body></html>";
        let result = inject_base_href(html, "/api/raw/");
        assert!(
            result.contains(r#"<base href="/api/raw/">"#),
            "<base> inside comment must not block injection; got: {result}"
        );
    }

    #[test]
    fn test_inject_base_href_inserts_after_html_when_no_head() {
        let html = "<html><body></body></html>";
        let result = inject_base_href(html, "/api/raw/");
        assert_eq!(
            result,
            r#"<html><base href="/api/raw/"><body></body></html>"#
        );
    }

    #[test]
    fn test_inject_base_href_returns_unchanged_for_non_html() {
        let text = "Hello, world!";
        assert_eq!(inject_base_href(text, "/api/raw/"), text);

        assert_eq!(inject_base_href("", "/api/raw/"), "");
    }

    #[test]
    fn test_inject_base_href_doctype_only_without_html_tag_unchanged() {
        let doctype_only = "<!DOCTYPE html><!-- comment --><p>no html element</p>";
        assert_eq!(
            inject_base_href(doctype_only, "/api/raw/"),
            doctype_only,
            "DOCTYPE-only/comment-only HTML fragment without <html> must be returned unchanged"
        );
    }

    #[test]
    fn test_inject_base_href_handles_non_ascii_in_head() {
        let html = "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n    <meta charset=\"UTF-8\">\n    <title>grand and sogrand in gf2 — reproducing yuan–médard–galligan–duffy</title>\n</head>\n<body></body>\n</html>";
        let result = inject_base_href(html, "/api/raw/docs/presentations/");
        assert!(
            result.contains("<base href=\"/api/raw/docs/presentations/\">"),
            "base tag must be injected even when <head> contains non-ASCII characters"
        );
        let head_open_end = result.find("<head>").unwrap() + "<head>".len();
        let base_start = result.find("<base").unwrap();
        assert_eq!(
            base_start, head_open_end,
            "base tag must be inserted immediately after <head>"
        );
    }

    fn seed_worktree_file(worktree: &std::path::Path, rel_path: &str, content: &[u8]) {
        let path = worktree.join(rel_path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    /// A repository declaring `[web] theme = theme` with `files` written into
    /// its worktree.
    fn themed_app(theme: Option<&str>, files: &[(&str, &str)]) -> (tempfile::TempDir, TestServer) {
        let web = theme.map_or(String::new(), |path| {
            format!("\n[web]\ntheme = \"{path}\"\n")
        });
        let (temp, executor) =
            setup_test_repo_with_config(&format!("[worktree]\nenforce_leases = \"off\"\n{web}"))
                .unwrap();
        for (path, content) in files {
            seed_worktree_file(temp.path(), path, content.as_bytes());
        }
        (temp, test_app(executor))
    }

    #[tokio::test]
    async fn test_get_theme_serves_the_declared_stylesheet_as_css_and_nothing_without_one() {
        let css = ":root { --accent: #123456; }";
        let (_temp, server) = themed_app(Some("design/theme.css"), &[("design/theme.css", css)]);
        let (_bare, bare) = themed_app(None, &[]);

        let served = server.get("/theme.css").await;
        let none = bare.get("/theme.css").await;

        served.assert_status_ok();
        assert_eq!(served.text(), css);
        assert_eq!(served.headers()["content-type"], "text/css; charset=utf-8");
        assert_eq!(served.headers()["x-content-type-options"], "nosniff");
        none.assert_status_ok();
        assert_eq!(none.text(), "");
    }

    #[tokio::test]
    async fn test_get_theme_refuses_a_path_leaving_the_repository_and_reports_a_missing_one() {
        let (_outside, outside) = themed_app(Some("../theme.css"), &[]);
        let (temp, linked) = themed_app(Some("theme.css"), &[]);
        let escape = tempfile::tempdir().unwrap();
        std::fs::write(escape.path().join("theme.css"), ":root {}").unwrap();
        std::os::unix::fs::symlink(
            escape.path().join("theme.css"),
            temp.path().join("theme.css"),
        )
        .unwrap();
        let (_missing, missing) = themed_app(Some("absent.css"), &[]);

        outside
            .get("/theme.css")
            .await
            .assert_status(StatusCode::BAD_REQUEST);
        linked
            .get("/theme.css")
            .await
            .assert_status(StatusCode::BAD_REQUEST);
        missing
            .get("/theme.css")
            .await
            .assert_status(StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_get_raw_wildcard_serves_svg() {
        let svg_content = br#"<svg xmlns="http://www.w3.org/2000/svg"><circle r="5"/></svg>"#;
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        seed_worktree_file(
            temp.path(),
            "docs/presentations/figures/fig4.svg",
            svg_content,
        );
        let server = test_app(executor);

        let response = server.get("/raw/docs/presentations/figures/fig4.svg").await;
        response.assert_status_ok();

        let ct = response
            .headers()
            .get("content-type")
            .expect("content-type")
            .to_str()
            .unwrap();
        assert!(
            ct.starts_with("image/svg+xml"),
            "expected image/svg+xml, got {ct}"
        );
        assert_eq!(response.as_bytes().as_ref(), svg_content.as_ref());
    }

    #[tokio::test]
    async fn test_get_raw_wildcard_html_injects_base_tag() {
        let html_content = b"<html><head></head><body></body></html>";
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        seed_worktree_file(temp.path(), "docs/presentations/deck.html", html_content);
        let server = test_app(executor);

        let response = server.get("/raw/docs/presentations/deck.html").await;
        response.assert_status_ok();

        let ct = response
            .headers()
            .get("content-type")
            .expect("content-type")
            .to_str()
            .unwrap();
        assert!(ct.starts_with("text/html"), "expected text/html, got {ct}");

        let csp = response
            .headers()
            .get("content-security-policy")
            .expect("CSP header must be present")
            .to_str()
            .unwrap();
        assert_eq!(
            csp, HTML_CSP_HEADER,
            "CSP header must match specified policy"
        );

        let body = response.text();
        assert!(
            body.contains(r#"<base href="/api/raw/docs/presentations/">"#),
            "base href not found in body: {body}"
        );
    }

    #[tokio::test]
    async fn test_get_raw_wildcard_rejects_path_traversal_dotdot() {
        // Axum normalizes `..` segments in the URL path before routing, so
        // `/raw/foo/../bar` becomes `/raw/bar` at the routing layer — the `..`
        // never reaches our handler.  The storage layer's repo-relative path
        // validation acts as defence-in-depth for any `..` that does arrive;
        // the HTTP-level invariant is already enforced by Axum.
        //
        // The normalised path `bar` doesn't exist, so the expected status is
        // 404 (not 400).
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server.get("/raw/foo/../bar").await;
        assert!(
            response.status_code().is_client_error(),
            "path traversal must produce a 4xx response, got {}",
            response.status_code()
        );
    }

    #[tokio::test]
    async fn test_get_raw_wildcard_rejects_embedded_dotdot() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server.get("/raw/a/../b").await;
        assert!(
            response.status_code().is_client_error(),
            "embedded .. must produce a 4xx response, got {}",
            response.status_code()
        );
    }

    #[tokio::test]
    async fn test_get_raw_wildcard_404_for_missing_file() {
        let server = test_app(memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&taxonomy_config()),
                ..MemoryDeclarations::default()
            },
        ));
        let response = server.get("/raw/definitely/does/not/exist.svg").await;
        assert_eq!(
            response.status_code(),
            status_of_error(PathReadError::NotFound(String::new()))
        );
    }

    #[tokio::test]
    async fn test_get_document_raw_html_with_commit_param() {
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        let id = link_html_document(temp.path(), &executor);
        let server = test_app(executor);
        let path = HTML_DOC;
        let url = format!("/issues/{}/documents/{}/raw?commit=abc1234", id, path);
        let response = server.get(&url).await;
        assert!(
            response.status_code() == StatusCode::NOT_FOUND || response.status_code().is_success(),
            "expected 404 or 200, got {}",
            response.status_code()
        );
    }

    #[tokio::test]
    async fn test_get_document_raw_preserves_existing_base_tag() {
        use jit::domain::Priority;
        use std::fs;

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();

        let id = executor
            .issues()
            .create_issue(
                "base tag test".to_string(),
                "desc".to_string(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;

        let original =
            r#"<html><head><base href="https://cdn.example.com/"></head><body>hi</body></html>"#;
        let doc_rel = "withbase.html";
        fs::write(temp.path().join(doc_rel), original).unwrap();
        executor
            .documents()
            .add_document_reference(&id, doc_rel, None, None, None)
            .unwrap();

        Box::leak(Box::new(temp));

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();

        let url = format!("/issues/{}/documents/{}/raw", id, doc_rel);
        let response = server.get(&url).await;
        response.assert_status_ok();
        let body = response.text();
        assert_eq!(
            body, original,
            "existing <base> must be preserved unchanged"
        );
    }

    #[tokio::test]
    async fn test_get_raw_wildcard_preserves_existing_base_tag() {
        let original =
            br#"<html><head><base href="https://cdn.example.com/"></head><body></body></html>"#;
        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();
        seed_worktree_file(temp.path(), "docs/deck.html", original);
        let server = test_app(executor);

        let response = server.get("/raw/docs/deck.html").await;
        response.assert_status_ok();
        let body = response.text();
        assert_eq!(
            body.as_bytes(),
            original,
            "existing <base> must be preserved unchanged by wildcard handler"
        );
    }

    #[test]
    fn test_compute_base_href_nested_path() {
        assert_eq!(
            compute_base_href("docs/presentations/deck.html"),
            "/api/raw/docs/presentations/"
        );
    }

    #[test]
    fn test_compute_base_href_root_level() {
        assert_eq!(compute_base_href("slide.html"), "/api/raw/");
    }

    #[test]
    fn test_compute_base_href_single_dir() {
        assert_eq!(compute_base_href("docs/index.html"), "/api/raw/docs/");
    }

    #[test]
    fn test_compute_base_href_percent_encodes_unicode_and_reserved_characters() {
        assert_eq!(
            compute_base_href("docs/Café & notes/deck.html"),
            "/api/raw/docs/Caf%C3%A9%20%26%20notes/"
        );
    }

    #[tokio::test]
    async fn test_get_raw_wildcard_rejects_symlink_escape() {
        use std::fs;
        use std::os::unix::fs as unix_fs;

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();

        let outside = tempfile::NamedTempFile::new().unwrap();
        fs::write(outside.path(), b"secret outside repo").unwrap();

        let link_path = temp.path().join("docs").join("secret.txt");
        fs::create_dir_all(link_path.parent().unwrap()).unwrap();
        unix_fs::symlink(outside.path(), &link_path).unwrap();

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();
        Box::leak(Box::new(temp));
        Box::leak(Box::new(outside));

        let response = server.get("/raw/docs/secret.txt").await;
        assert_eq!(
            response.status_code(),
            status_of_error(PathReadError::InvalidPath(String::new())),
            "symlink escaping repo root must be rejected with 400"
        );
    }

    #[tokio::test]
    async fn test_get_document_raw_rejects_symlink_escape() {
        use jit::domain::Priority;
        use std::fs;
        use std::os::unix::fs as unix_fs;

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();

        let outside = tempfile::NamedTempFile::new().unwrap();
        fs::write(outside.path(), b"secret outside repo").unwrap();

        // Symlink at a repo-root-level path (the issue-scoped route
        // `/issues/:id/documents/:path/raw` treats `:path` as a single URL
        // segment, so we use a non-nested doc path here).
        let doc_rel = "secret.txt";
        let link_path = temp.path().join(doc_rel);
        unix_fs::symlink(outside.path(), &link_path).unwrap();

        let id = executor
            .issues()
            .create_issue(
                "Symlink escape repro".to_string(),
                "desc".to_string(),
                Priority::Normal,
                vec![],
                vec![],
                None,
                None,
                None,
                false,
            )
            .unwrap()
            .issue
            .id;
        executor
            .documents()
            .add_document_reference(&id, doc_rel, None, None, None)
            .unwrap();

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();
        Box::leak(Box::new(temp));
        Box::leak(Box::new(outside));

        let url = format!("/issues/{}/documents/{}/raw", id, doc_rel);
        let response = server.get(&url).await;
        assert_eq!(
            response.status_code(),
            status_of_error(PathReadError::InvalidPath(String::new())),
            "symlink escaping repo root must be rejected on issue-scoped raw endpoint"
        );
    }

    #[tokio::test]
    async fn test_get_document_raw_by_path_rejects_symlink_escape() {
        use std::fs;
        use std::os::unix::fs as unix_fs;

        let (temp, executor) =
            setup_test_repo_with_config("[worktree]\nenforce_leases = \"off\"\n").unwrap();

        let outside = tempfile::NamedTempFile::new().unwrap();
        fs::write(outside.path(), b"secret outside repo").unwrap();

        let link_rel = "docs/escape.txt";
        let link_path = temp.path().join(link_rel);
        fs::create_dir_all(link_path.parent().unwrap()).unwrap();
        unix_fs::symlink(outside.path(), &link_path).unwrap();

        let tracker = Arc::new(ChangeTracker::new(16));
        let state = AppState {
            executor: Arc::new(executor),
            tracker,
            capture_cache: Default::default(),
            project_name: "test-project".to_string(),
            shutdown: CancellationToken::new(),
        };
        let server = TestServer::new(create_routes(state)).unwrap();
        Box::leak(Box::new(temp));
        Box::leak(Box::new(outside));

        let response = server
            .get("/documents/raw")
            .add_query_param("path", link_rel)
            .await;
        assert_eq!(
            response.status_code(),
            status_of_error(PathReadError::InvalidPath(String::new())),
            "symlink escaping repo root must be rejected on path-only raw endpoint"
        );
    }
}
