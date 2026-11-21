import { afterEach, describe, expect, it, vi } from 'vitest';
import { render, waitFor } from '@testing-library/react';
import { useState } from 'react';
import type { Node } from 'reactflow';
import { GraphView } from '../GraphView';

const flow = vi.hoisted(() => ({
  props: null as null | {
    nodes: Node[];
    onNodeClick: (event: unknown, node: Node) => void;
  },
}));

vi.mock('reactflow', () => ({
  default: (props: NonNullable<typeof flow.props>) => {
    flow.props = props;
    return null;
  },
  Controls: () => null,
  Background: () => null,
  useNodesState: (initial: Node[]) => {
    const [nodes, setNodes] = useState(initial);
    return [nodes, setNodes, vi.fn()];
  },
  useEdgesState: (initial: unknown[]) => {
    const [edges, setEdges] = useState(initial);
    return [edges, setEdges, vi.fn()];
  },
  MarkerType: { ArrowClosed: 'arrowclosed' },
  Position: { Left: 'left', Right: 'right' },
}));

vi.mock('../../../api/client', () => {
  const node = (id: string, type: string, parent: string | null, children: string[], rank: number) => ({
    id, label: id, state: 'ready', priority: 'normal', labels: [], blocked: false,
    type, parent, children, cluster: 'epic-1', rank,
  });
  return {
    API_BASE: '/api',
    apiClient: {
      getGraph: vi.fn(() => Promise.resolve({
        count: 3,
        nodes: [
          node('epic-1', 'epic', null, ['task-1', 'task-2'], 1),
          node('task-1', 'task', 'epic-1', [], 0),
          node('task-2', 'task', 'epic-1', [], 0),
        ],
        edges: [
          { from: 'epic-1', to: 'task-1' },
          { from: 'epic-1', to: 'task-2' },
        ],
      })),
      getHierarchy: vi.fn(() => Promise.resolve({
        types: { epic: 1, task: 2 },
        strategic_types: ['epic'],
        icons: {},
      })),
    },
  };
});

async function renderExpandedClusterGraph(onNodeClick: (id: string) => void) {
  const store = new Map([['jit.graph.expansionState', JSON.stringify({ 'epic-1': true })]]);
  vi.stubGlobal('localStorage', {
    getItem: (key: string) => store.get(key) ?? null,
    setItem: (key: string, value: string) => void store.set(key, value),
    removeItem: (key: string) => void store.delete(key),
  });
  render(<GraphView layoutAlgorithm="compact" onNodeClick={onNodeClick} />);
  await waitFor(() => expect(flow.props?.nodes.some(n => n.type === 'group')).toBe(true));
  const nodes = flow.props!.nodes;
  return {
    clusterBox: nodes.find(n => n.type === 'group')!,
    issueNode: nodes.find(n => n.id === 'task-1')!,
  };
}

describe('GraphView node click', () => {
  afterEach(() => vi.unstubAllGlobals());

  it('test_handle_node_click_ignores_cluster_box_click', async () => {
    const onNodeClick = vi.fn();
    const { clusterBox } = await renderExpandedClusterGraph(onNodeClick);
    flow.props!.onNodeClick({}, clusterBox);
    expect(onNodeClick).not.toHaveBeenCalled();
  });

  it('test_handle_node_click_selects_issue_node_click', async () => {
    const onNodeClick = vi.fn();
    const { issueNode } = await renderExpandedClusterGraph(onNodeClick);
    expect(issueNode).toBeDefined();
    flow.props!.onNodeClick({}, issueNode);
    expect(onNodeClick).toHaveBeenCalledExactlyOnceWith('task-1');
  });
});
