export type State = 'backlog' | 'ready' | 'in_progress' | 'gated' | 'done' | 'rejected' | 'archived';
export type Priority = 'low' | 'normal' | 'high' | 'critical';

export interface DocumentReference {
  path: string;
  commit?: string;
  label?: string;
  doc_type?: string;
}

/** Where a listed document sits: inside the issue's own directory, or outside it. */
export type DocumentOrigin = 'owned' | 'external';

/** One entry of an issue's document listing, the one `jit doc list` reports. */
export interface ListedDocument extends DocumentReference {
  origin: DocumentOrigin;
}

export interface GateState {
  status: 'pending' | 'passed' | 'failed';
  updated_by?: string;
  updated_at: string;
  run_id?: string;
}

export interface GateDefinition {
  key: string;
  title: string;
  description: string;
  stage: 'precheck' | 'postcheck';
  mode: 'manual' | 'auto';
}

export interface GateRunSummary {
  run_id: string;
  key: string;
  stage: 'precheck' | 'postcheck';
  status: 'passed' | 'failed' | 'error' | 'pending';
  started_at: string;
  completed_at?: string;
  duration_ms?: number;
  exit_code?: number;
  termination?: GateRunTermination;
  command: string;
  commit?: string;
  branch?: string;
  by?: string;
  message?: string;
  inputs_digest?: string;
  origin: GateVerdictOrigin;
  evaluation_stability: GateEvaluationStability;
}

/** What ended a checker when jit ended it: its declared timeout. */
export interface GateRunTermination {
  cause: 'timeout';
  timeout_seconds: number;
}

/** Where a recorded gate verdict came from: this run's own checker execution,
 * an earlier run over the same declared inputs, addressed by `source_issue`
 * and `source_run`, or a manual attestation. */
export type GateVerdictOrigin =
  | { derivation: 'executed' }
  | { derivation: 'reused'; source_issue: string; source_run: string }
  | { derivation: 'attested' };

/** Whether the evaluation inputs held still through recording. */
export type GateEvaluationStability = 'stable' | 'inputs_moved';

export interface GateRunDetail extends GateRunSummary {
  stdout: string;
  stderr: string;
}

/** A dependency entry of an issue: its id and the server-derived short id. */
export interface DependencyRef {
  id: string;
  short_id: string;
}

export interface Issue {
  id: string;
  /** Server-derived short id; clients display it rather than truncating `id`. */
  short_id: string;
  title: string;
  description: string;
  state: State;
  priority: Priority;
  assignee?: string;
  dependencies: DependencyRef[];
  labels: string[];
  documents: ListedDocument[];
  gates_required: string[];
  gates_status: Record<string, GateState>;
  created_at: string;
  updated_at: string;
}

/**
 * One node of `GET /graph`: display fields plus the DAG-resolved placement the
 * server computes with the core resolver. `type`, `parent`, `children`,
 * `cluster`, and `rank` are authoritative; the client reads them and derives
 * none of them.
 */
export interface GraphNode {
  id: string;
  /** Server-derived short id; clients display it rather than truncating `id`. */
  short_id: string;
  label: string;
  state: State;
  priority: Priority;
  assignee?: string;
  labels: string[];
  blocked: boolean;
  /** The node's `type:` label value, or `null` when it carries none. */
  type: string | null;
  /** Nearest dominating container, or `null` for a root. */
  parent: string | null;
  /** Inverse of `parent`, sorted by id. */
  children: string[];
  /** Strategic root of the parent chain, or `null` for an orphan. */
  cluster: string | null;
  /** Longest dependency-path length from this node to a sink. */
  rank: number;
}

export interface GraphEdge {
  from: string;
  to: string;
}

export interface GraphData {
  /** Number of entries in `nodes`. */
  count: number;
  nodes: GraphNode[];
  edges: GraphEdge[];
}

export interface SearchMatch {
  text: string;
  start: number;
  end: number;
}

export interface SearchResult {
  issue_id?: string;
  path: string;
  line_number: number;
  line_text: string;
  matches: SearchMatch[];
}

export interface SearchResponse {
  query: string;
  total: number;
  results: SearchResult[];
  duration_ms: number;
}

export interface DocumentContent {
  path: string;
  commit: string;
  content: string;
  content_type: string;
}

export interface CommitInfo {
  commit: string;
  author: string;
  date: string;
  message: string;
}

export interface DocumentHistory {
  path: string;
  commits: CommitInfo[];
}

export interface NamespaceInfo {
  description: string;
  unique: boolean;
}

export interface ConfigHierarchy {
  types: Record<string, number>;
  strategic_types: string[];
  icons?: Record<string, string>;
}

export interface ConfigNamespaces {
  namespaces: Record<string, NamespaceInfo>;
}
