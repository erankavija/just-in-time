import type { GraphNode, GraphEdge } from '../types/models';
import type {
  HierarchyConfig,
  HierarchyLevelMap,
  SubgraphCluster,
  ClusteredGraph,
  ExpansionState,
  VirtualEdge
} from '../types/subgraphCluster';

/**
 * Get the hierarchy level for a node from the type the server resolved for it.
 * @param node - The node to get level for
 * @param hierarchy - Hierarchy level mapping from config
 * @returns Numeric level (lower = more strategic), or Infinity for a node whose type is absent or absent from the hierarchy
 */
export function getNodeLevel(node: GraphNode, hierarchy: HierarchyLevelMap): number {
  const level = node.type != null ? hierarchy[node.type] : undefined;
  return level !== undefined ? level : Infinity;
}

/**
 * Select the type whose nodes form the primary clusters: the served strategic
 * type with the greatest served level among the types present in `nodes`.
 * More strategic types stay visible nodes outside the clusters.
 *
 * @returns The container type, or null when no served strategic type is present
 */
export function selectClusterContainerType(
  nodes: GraphNode[],
  hierarchy: Pick<HierarchyConfig, 'levels' | 'strategicTypes'>
): string | null {
  const present = new Set(nodes.map(n => n.type));
  return hierarchy.strategicTypes
    .filter(type => present.has(type) && hierarchy.levels[type] !== undefined)
    .reduce<string | null>(
      (best, type) => best === null || hierarchy.levels[type] > hierarchy.levels[best] ? type : best,
      null
    );
}

/**
 * Assign nodes to clusters at a specific hierarchy level.
 *
 * Presentation as a pure projection of the resolution the server ships: cluster
 * membership follows each node's `parent` field, the single source of
 * containment facts. A node belongs to the container it reaches by walking up
 * that parent chain to the nearest container ancestor. Nodes with no such
 * ancestor are orphans; the container node itself owns its own cluster.
 *
 * @param nodes - Nodes to cluster
 * @param edges - Edges between these nodes (`from → to` = "from depends on to")
 * @param hierarchy - Hierarchy level mapping
 * @param containerLevel - The hierarchy level whose nodes are containers
 * @param containerType - When given, only nodes of this type at `containerLevel` are containers
 * @returns Clustered graph with containers and their children
 */
export function assignNodesToClusters(
  nodes: GraphNode[],
  edges: GraphEdge[],
  hierarchy: HierarchyLevelMap,
  containerLevel: number,
  containerType?: string
): ClusteredGraph {
  const containerNodes = nodes.filter(n =>
    getNodeLevel(n, hierarchy) === containerLevel &&
    (containerType === undefined || n.type === containerType)
  );

  if (containerNodes.length === 0) {
    return { clusters: new Map(), crossClusterEdges: [], orphanNodes: nodes };
  }

  const parentById = new Map(nodes.map(n => [n.id, n.parent]));
  const containerIds = new Set(containerNodes.map(n => n.id));

  // The container that owns `id`: walk up the served parent chain to the
  // nearest container ancestor.
  const ownerOf = (id: string): string | null => {
    let cur: string | null = id;
    const seen = new Set<string>();
    while (cur !== null && !seen.has(cur)) {
      if (containerIds.has(cur)) return cur;
      seen.add(cur);
      cur = parentById.get(cur) ?? null;
    }
    return null;
  };

  // Group nodes by owning container. Seed every container (container first) so a
  // childless container still forms a cluster.
  const members = new Map<string, GraphNode[]>();
  for (const container of containerNodes) members.set(container.id, [container]);
  const assignment = new Map<string, string>(); // node id -> cluster id
  for (const node of nodes) {
    const owner = ownerOf(node.id);
    if (owner !== null) {
      if (node.id !== owner) members.get(owner)!.push(node);
      assignment.set(node.id, owner);
    }
  }

  const clusters = new Map<string, SubgraphCluster>();
  for (const container of containerNodes) {
    const clusterNodes = members.get(container.id)!;
    const clusterNodeIds = new Set(clusterNodes.map(n => n.id));
    clusters.set(container.id, {
      containerId: container.id,
      containerLevel,
      parentClusterId: null, // Top-level cluster, no parent
      nodes: clusterNodes,
      internalEdges: edges.filter(e => clusterNodeIds.has(e.from) && clusterNodeIds.has(e.to)),
      outgoingEdges: edges.filter(e => clusterNodeIds.has(e.from) && !clusterNodeIds.has(e.to)),
      incomingEdges: edges.filter(e => !clusterNodeIds.has(e.from) && clusterNodeIds.has(e.to)),
    });
  }

  // An edge crosses clusters when both endpoints are assigned to different ones.
  const crossClusterEdges = edges.filter(edge => {
    const from = assignment.get(edge.from);
    const to = assignment.get(edge.to);
    return from !== undefined && to !== undefined && from !== to;
  });

  const orphanNodes = nodes.filter(n => !assignment.has(n.id));

  return {
    clusters,
    crossClusterEdges,
    orphanNodes,
  };
}

/**
 * Build a node → parent-container map for collapse-time edge aggregation.
 *
 * Each node's `parent` is its nearest dominating container. Only containers can
 * be collapsed, so this chain is exactly what {@link aggregateEdgesForCollapsed}
 * walks up to find a hidden node's visible representative.
 *
 * @param nodes - All nodes in the graph
 * @returns Map of node ID → parent container ID
 */
function buildContainerMap(nodes: GraphNode[]): Map<string, string> {
  return new Map(
    nodes
      .filter((node): node is GraphNode & { parent: string } => node.parent !== null)
      .map(node => [node.id, node.parent])
  );
}

/**
 * Aggregate edges for collapsed containers.
 * When a container is collapsed, all edges to/from its children are "bubbled up"
 * to the container itself, creating virtual edges.
 *
 * @param nodes - All nodes in the cluster/graph
 * @param edges - All edges in the cluster/graph
 * @param expansionState - Which containers are expanded/collapsed
 * @returns Array of virtual edges representing aggregated child edges
 */
export function aggregateEdgesForCollapsed(
  nodes: GraphNode[],
  edges: GraphEdge[],
  expansionState: ExpansionState
): VirtualEdge[] {
  // Build map of which nodes are children of which containers
  const containerMap = buildContainerMap(nodes);

  // Helper: Get the visible representative for a node
  const getVisibleRepresentative = (nodeId: string): string => {
    // Traverse up the container hierarchy to find the topmost collapsed ancestor
    let current = nodeId;
    let parent = containerMap.get(current);
    
    // Keep going up until we find no more parents
    while (parent) {
      if (expansionState[parent] === false) {
        // Parent is collapsed, so everything inside it is hidden
        // The collapsed parent becomes the representative
        current = parent;
      }
      // Continue up to the next level
      parent = containerMap.get(parent);
    }
    
    return current;
  };
  
  // Collect edges that need aggregation
  const edgeAggregation = new Map<string, { from: string; to: string; sourceIds: string[] }>();
  
  edges.forEach(edge => {
    const fromRep = getVisibleRepresentative(edge.from);
    const toRep = getVisibleRepresentative(edge.to);
    
    // Only create virtual edges if at least one endpoint changed (got aggregated)
    if (fromRep === edge.from && toRep === edge.to) {
      // Both endpoints visible as-is, no aggregation needed
      return;
    }
    
    // Skip internal edges within same collapsed container
    if (fromRep === toRep) return;
    
    // Create virtual edge
    const key = `${fromRep}→${toRep}`;
    const edgeId = `${edge.from}→${edge.to}`;
    
    if (!edgeAggregation.has(key)) {
      edgeAggregation.set(key, {
        from: fromRep,
        to: toRep,
        sourceIds: [],
      });
    }
    
    edgeAggregation.get(key)!.sourceIds.push(edgeId);
  });
  
  // Convert to VirtualEdge array
  return Array.from(edgeAggregation.values()).map(agg => ({
    from: agg.from,
    to: agg.to,
    count: agg.sourceIds.length,
    sourceEdgeIds: agg.sourceIds,
  }));
}
