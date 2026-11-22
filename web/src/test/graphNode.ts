import type { GraphNode } from '../types/models';

/**
 * Build one node of a `GET /graph` payload for tests.
 *
 * Resolution fields are server-owned; fixtures set them directly instead of
 * deriving them from edges.
 *
 * Defaults describe an untyped, unresolved orphan; override what the case needs.
 */
export function graphNode(id: string, overrides: Partial<GraphNode> = {}): GraphNode {
  return {
    id,
    short_id: id,
    label: id,
    state: 'ready',
    priority: 'normal',
    labels: [],
    blocked: false,
    type: null,
    parent: null,
    children: [],
    cluster: null,
    rank: 0,
    ...overrides,
  };
}
