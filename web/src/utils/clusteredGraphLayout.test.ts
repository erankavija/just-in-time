import { describe, it, expect } from 'vitest';
import { prepareClusteredGraphForReactFlow } from './clusteredGraphLayout';
import { graphNode } from '../test/graphNode';
import type { GraphNode, GraphEdge } from '../types/models';
import type { HierarchyConfig, ExpansionState } from '../types/subgraphCluster';

describe('clusteredGraphLayout', () => {
  describe('prepareClusteredGraphForReactFlow', () => {
    const hierarchy: HierarchyConfig = {
      levels: { epic: 2, story: 3, task: 4 },
      strategicTypes: ['epic'],
    };

    it('should convert simple graph to clustered format', () => {
      const nodes: GraphNode[] = [
        graphNode('epic-1', { type: 'epic', children: ['task-1'], cluster: 'epic-1', rank: 1 }),
        graphNode('task-1', { type: 'task', parent: 'epic-1', cluster: 'epic-1', rank: 0 }),
      ];

      const edges: GraphEdge[] = [
        { from: 'epic-1', to: 'task-1' },
      ];

      const expansionState: ExpansionState = {
        'epic-1': true, // Expanded
      };

      const result = prepareClusteredGraphForReactFlow(nodes, edges, hierarchy, expansionState);

      // Should only have epic cluster, not task sub-cluster
      expect(result.clusters.length).toBe(1);
      expect(result.visibleNodes).toHaveLength(2); // Epic + Task both visible
      expect(result.visibleEdges).toHaveLength(1); // Internal edge
      expect(result.virtualEdges).toHaveLength(0); // No collapsed containers
    });

    it('should hide children when container is collapsed', () => {
      const nodes: GraphNode[] = [
        graphNode('epic-1', { type: 'epic', children: ['task-1', 'task-2'], cluster: 'epic-1', rank: 1 }),
        graphNode('task-1', { type: 'task', parent: 'epic-1', cluster: 'epic-1', rank: 0 }),
        graphNode('task-2', { type: 'task', parent: 'epic-1', cluster: 'epic-1', rank: 0 }),
      ];

      const edges: GraphEdge[] = [
        { from: 'epic-1', to: 'task-1' },
        { from: 'epic-1', to: 'task-2' },
      ];

      const expansionState: ExpansionState = {
        'epic-1': false, // Collapsed
      };

      const result = prepareClusteredGraphForReactFlow(nodes, edges, hierarchy, expansionState);

      expect(result.visibleNodes).toHaveLength(1); // Only epic visible
      expect(result.visibleNodes[0].id).toBe('epic-1');
      expect(result.visibleEdges).toHaveLength(0); // Internal edges hidden
    });

    it('should create virtual edges for collapsed containers', () => {
      // Setup: epic-1 contains task-1, which depends on epic-2's task-2
      const nodes: GraphNode[] = [
        graphNode('epic-1', { type: 'epic', children: ['task-1'], cluster: 'epic-1', rank: 2 }),
        graphNode('epic-2', { type: 'epic', children: ['task-2'], cluster: 'epic-2', rank: 1 }),
        graphNode('task-1', { type: 'task', parent: 'epic-1', cluster: 'epic-1', rank: 1 }),
        graphNode('task-2', { type: 'task', parent: 'epic-2', cluster: 'epic-2', rank: 0 }),
      ];

      const edges: GraphEdge[] = [
        { from: 'epic-1', to: 'task-1' },
        { from: 'epic-2', to: 'task-2' },
        { from: 'task-1', to: 'task-2' }, // Cross-cluster edge
      ];

      const expansionState: ExpansionState = {
        'epic-1': false, // Collapsed
        'epic-2': true,  // Expanded
      };

      const result = prepareClusteredGraphForReactFlow(nodes, edges, hierarchy, expansionState);

      // Epic-1 collapsed → task-1 hidden
      // Virtual edge should be: epic-1 → task-2 (aggregated from task-1 → task-2)
      expect(result.virtualEdges).toHaveLength(1);
      expect(result.virtualEdges[0].from).toBe('epic-1');
      expect(result.virtualEdges[0].to).toBe('task-2');
      expect(result.virtualEdges[0].count).toBe(1);

      // Visible nodes: epic-1, epic-2, task-2 (task-1 hidden)
      expect(result.visibleNodes).toHaveLength(3);
      expect(result.visibleNodes.map(n => n.id).sort()).toEqual(['epic-1', 'epic-2', 'task-2']);
    });

    it('should handle multiple clusters with cross-cluster edges', () => {
      const nodes: GraphNode[] = [
        graphNode('epic-1', { type: 'epic', children: ['task-1'], cluster: 'epic-1', rank: 1 }),
        graphNode('epic-2', { type: 'epic', children: ['task-2'], cluster: 'epic-2', rank: 2 }),
        graphNode('task-1', { type: 'task', parent: 'epic-1', cluster: 'epic-1', rank: 0 }),
        graphNode('task-2', { type: 'task', parent: 'epic-2', cluster: 'epic-2', rank: 1 }),
      ];

      const edges: GraphEdge[] = [
        { from: 'epic-1', to: 'task-1' },
        { from: 'epic-2', to: 'task-2' },
        { from: 'task-2', to: 'task-1' }, // Cross-cluster
      ];

      const expansionState: ExpansionState = {
        'epic-1': true,
        'epic-2': true,
      };

      const result = prepareClusteredGraphForReactFlow(nodes, edges, hierarchy, expansionState);

      expect(result.clusters.length).toBe(2);
      expect(result.visibleNodes).toHaveLength(4); // All nodes visible

      // Should have cross-cluster edge preserved
      const crossEdge = result.visibleEdges.find(
        e => e.from === 'task-2' && e.to === 'task-1'
      );
      expect(crossEdge).toBeDefined();
    });

    it('should provide cluster metadata for UI rendering', () => {
      const nodes: GraphNode[] = [
        graphNode('epic-1', { type: 'epic', children: ['story-1'], cluster: 'epic-1', rank: 2 }),
        graphNode('story-1', { type: 'story', parent: 'epic-1', children: ['task-1', 'task-2'], cluster: 'epic-1', rank: 1 }),
        graphNode('task-1', { type: 'task', parent: 'story-1', cluster: 'epic-1', rank: 0 }),
        graphNode('task-2', { type: 'task', parent: 'story-1', cluster: 'epic-1', rank: 0 }),
      ];

      const edges: GraphEdge[] = [
        { from: 'epic-1', to: 'story-1' },
        { from: 'story-1', to: 'task-1' },
        { from: 'story-1', to: 'task-2' },
      ];

      const expansionState: ExpansionState = {
        'epic-1': true,
        'story-1': false, // Story collapsed
      };

      const result = prepareClusteredGraphForReactFlow(nodes, edges, hierarchy, expansionState);

      const cluster = result.clusters.find(c => c.containerId === 'epic-1')!;
      expect(cluster).toBeDefined();
      expect(cluster.nodes).toHaveLength(4); // All 4 nodes in cluster

      // Visible nodes should be epic + story (tasks hidden by collapsed story)
      expect(result.visibleNodes).toHaveLength(2);
      expect(result.visibleNodes.map(n => n.id).sort()).toEqual(['epic-1', 'story-1']);
    });

    it('should handle empty expansion state (all expanded by default)', () => {
      const nodes: GraphNode[] = [
        graphNode('epic-1', { type: 'epic', children: ['task-1'], cluster: 'epic-1', rank: 1 }),
        graphNode('task-1', { type: 'task', parent: 'epic-1', cluster: 'epic-1', rank: 0 }),
      ];

      const edges: GraphEdge[] = [
        { from: 'epic-1', to: 'task-1' },
      ];

      const result = prepareClusteredGraphForReactFlow(nodes, edges, hierarchy, {});

      // Empty expansion state means everything collapsed (default: false)
      // Only epic-1 visible, task-1 hidden
      expect(result.visibleNodes).toHaveLength(1);
      expect(result.visibleNodes[0].id).toBe('epic-1');
    });

    describe('cluster selection from the served hierarchy', () => {
      // A hierarchy sharing no type name, strategic type or level with this repository.
      const foreign: HierarchyConfig = {
        levels: { program: 10, workstream: 20, deliverable: 35, step: 50 },
        strategicTypes: ['program', 'workstream'],
      };
      const nodes: GraphNode[] = [
        graphNode('p', { type: 'program', children: ['w'], cluster: 'p', rank: 3 }),
        graphNode('w', { type: 'workstream', parent: 'p', children: ['d'], cluster: 'p', rank: 2 }),
        graphNode('d', { type: 'deliverable', parent: 'w', children: ['s'], cluster: 'p', rank: 1 }),
        graphNode('s', { type: 'step', parent: 'd', cluster: 'p', rank: 0 }),
      ];
      const edges: GraphEdge[] = [
        { from: 'p', to: 'w' },
        { from: 'w', to: 'd' },
        { from: 'd', to: 's' },
      ];
      const allExpanded: ExpansionState = { p: true, w: true, d: true };

      it('test_prepare_clustered_graph_clusters_on_the_selected_strategic_type_of_a_foreign_hierarchy', () => {
        const result = prepareClusteredGraphForReactFlow(nodes, edges, foreign, allExpanded);

        const primary = result.clusters.filter(c => c.parentClusterId === null);
        expect(primary.map(c => c.containerId)).toEqual(['w']);
        expect(result.orphanNodes.map(n => n.id)).toEqual(['p']);
      });

      it('test_prepare_clustered_graph_sub_clusters_at_the_next_served_level_when_levels_are_not_contiguous', () => {
        const result = prepareClusteredGraphForReactFlow(nodes, edges, foreign, allExpanded);

        const sub = result.clusters.filter(c => c.parentClusterId !== null);
        expect(sub.map(c => [c.containerId, c.parentClusterId])).toEqual([['d', 'w']]);
        expect(sub[0].nodes.map(n => n.id).sort()).toEqual(['d', 's']);
      });

      it('test_prepare_clustered_graph_keeps_a_non_strategic_type_at_the_container_level_out_of_containers', () => {
        const sharedLevel: HierarchyConfig = {
          ...foreign,
          levels: { ...foreign.levels, initiative: foreign.levels.workstream },
        };
        const withPeer = [
          ...nodes,
          graphNode('i', { type: 'initiative', parent: 'p', children: [], cluster: 'p', rank: 2 }),
        ];

        const result = prepareClusteredGraphForReactFlow(withPeer, edges, sharedLevel, allExpanded);

        const primary = result.clusters.filter(c => c.parentClusterId === null);
        expect(primary.map(c => c.containerId)).toEqual(['w']);
        expect(result.orphanNodes.map(n => n.id).sort()).toEqual(['i', 'p']);
      });

      it('test_prepare_clustered_graph_renders_unclustered_when_no_strategic_type_is_served', () => {
        const result = prepareClusteredGraphForReactFlow(
          nodes, edges, { ...foreign, strategicTypes: [] }, {}
        );

        expect(result.clusters).toEqual([]);
        expect(result.visibleNodes).toEqual(nodes);
        expect(result.visibleEdges).toEqual(edges);
      });

      it('test_prepare_clustered_graph_renders_unclustered_when_no_served_strategic_type_is_present', () => {
        const present = nodes.filter(n => n.type === 'deliverable' || n.type === 'step');
        const presentEdges = edges.filter(e => e.from === 'd');

        const result = prepareClusteredGraphForReactFlow(present, presentEdges, foreign, {});

        expect(result.clusters).toEqual([]);
        expect(result.visibleNodes).toEqual(present);
        expect(result.visibleEdges).toEqual(presentEdges);
      });
    });
  });
});
