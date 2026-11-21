//! Dependency graph operations and validation.
//!
//! Provides DAG enforcement, cycle detection, and graph traversal operations.
//!
//! The graph module provides a generic `DependencyGraph<T>` that works with any
//! type implementing the `GraphNode` trait. This allows the same DAG algorithms
//! to be used for issues, tasks, packages, or any other dependency relationships.

use std::collections::{HashMap, HashSet, VecDeque};
use std::convert::Infallible;
use std::hash::Hash;
use thiserror::Error;

pub mod hierarchy;
pub mod keyed;

pub use keyed::{find_keyed_cycle, keyed_topological_order};

/// Which way a traversal follows dependency edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Outgoing edges: the nodes a node depends on.
    Dependencies,
    /// Incoming edges: the nodes that depend on a node.
    Dependents,
}

/// One node of a depth-bounded unfolding of the graph ([`DependencyGraph::expand`]).
///
/// Each reachable node is unfolded at one occurrence, on a shortest path from
/// the expansion root; its other occurrences are references without children,
/// so the tree has at most one occurrence per node plus one per edge.
#[derive(Debug)]
pub struct Expansion<'a, T> {
    /// The node this occurrence stands for.
    pub node: &'a T,
    /// Distance from the expansion root, counting from 1.
    pub level: u32,
    /// Whether this occurrence refers to the node's unfolded occurrence elsewhere.
    pub reference: bool,
    /// Occurrences of this node's own neighbours, empty for a reference and at
    /// the depth bound.
    pub children: Vec<Expansion<'a, T>>,
}

/// Trait for types that can participate in a dependency graph
///
/// Types implementing this trait can be used with `DependencyGraph` to enforce
/// DAG properties, detect cycles, and perform graph traversals.
pub trait GraphNode {
    /// Identity preserved across graph queries.
    type Id: Clone + Eq + Hash + Ord;

    /// Unique identifier for this node
    fn id(&self) -> &Self::Id;

    /// IDs of nodes this node depends on
    fn dependencies(&self) -> impl Iterator<Item = &Self::Id> + '_;
}

/// Errors that can occur during graph operations
#[derive(Debug, Error, PartialEq)]
pub enum GraphError<Id> {
    /// A cycle was detected in the dependency graph
    #[error("Cycle detected: adding dependency would create a cycle")]
    CycleDetected,
    /// Identity of a reference to an absent node.
    #[error("Node not found: {id}")]
    NodeNotFound { id: Id },
}

/// A breadth-first visit order and the first predecessor of each non-seed node.
#[derive(Debug)]
pub struct BreadthFirstWalk<Id> {
    pub reached: Vec<(Id, u32)>,
    pub predecessors: HashMap<Id, Id>,
}

/// Visit admitted nodes once, in breadth-first order, with seeds at distance 0.
/// Rejected nodes are neither reached nor expanded. A bound of 0 is unlimited;
/// neighbours at the bound are not loaded. The first neighbour error ends the walk.
pub fn breadth_first_walk<Id, I, E>(
    seeds: impl IntoIterator<Item = Id>,
    max_distance: u32,
    mut neighbours: impl FnMut(&Id) -> Result<I, E>,
    mut admits: impl FnMut(&Id) -> bool,
) -> Result<BreadthFirstWalk<Id>, E>
where
    Id: Clone + Eq + Hash,
    I: IntoIterator<Item = Id>,
{
    let mut visited = HashSet::new();
    let mut queue: VecDeque<_> = seeds
        .into_iter()
        .filter(|id| visited.insert(id.clone()) && admits(id))
        .map(|id| (id, 0))
        .collect();
    let mut reached = Vec::new();
    let mut predecessors = HashMap::new();

    while let Some((id, distance)) = queue.pop_front() {
        if max_distance == 0 || distance < max_distance {
            for neighbour in neighbours(&id)? {
                if visited.insert(neighbour.clone()) && admits(&neighbour) {
                    predecessors.insert(neighbour.clone(), id.clone());
                    queue.push_back((neighbour, distance + 1));
                }
            }
        }
        reached.push((id, distance));
    }

    Ok(BreadthFirstWalk {
        reached,
        predecessors,
    })
}

/// Generic dependency graph with cycle detection and traversal
///
/// Provides DAG enforcement and graph operations for any type implementing `GraphNode`.
/// All methods are pure functions that do not modify the graph structure.
pub struct DependencyGraph<'a, T: GraphNode> {
    nodes: HashMap<T::Id, &'a T>,
    /// Reverse-dependency index: each depended-on id's dependents, deduplicated
    /// and sorted by id so a dependents traversal is deterministic. Built once in
    /// [`new`](Self::new); every dependents query reads it.
    dependents: HashMap<&'a T::Id, Vec<&'a T>>,
}

impl<'a, T: GraphNode> DependencyGraph<'a, T> {
    /// Create a new dependency graph from a list of nodes, building its
    /// reverse-dependency index in O(V + E log E).
    pub fn new(nodes: &[&'a T]) -> Self {
        let nodes_map: HashMap<T::Id, &'a T> = nodes
            .iter()
            .map(|node| (node.id().clone(), *node))
            .collect();
        let mut dependents: HashMap<&'a T::Id, Vec<&'a T>> = HashMap::new();
        nodes_map.values().for_each(|node| {
            node.dependencies()
                .for_each(|dep| dependents.entry(dep).or_default().push(*node))
        });
        dependents.values_mut().for_each(|list| {
            list.sort_unstable_by(|a, b| a.id().cmp(b.id()));
            list.dedup_by(|a, b| a.id() == b.id());
        });

        Self {
            nodes: nodes_map,
            dependents,
        }
    }

    /// The ids `id` reaches by one edge in `direction`: dependency-declaration
    /// order for [`Direction::Dependencies`], id order for
    /// [`Direction::Dependents`].
    fn neighbors(&self, id: &T::Id, direction: Direction) -> Vec<&'a T::Id> {
        match direction {
            Direction::Dependencies => self
                .nodes
                .get(id)
                .map(|node| node.dependencies().collect())
                .unwrap_or_default(),
            Direction::Dependents => self.dependents_of(id).map(GraphNode::id).collect(),
        }
    }

    /// The direct dependents of `id`, read from the reverse index.
    fn dependents_of(&self, id: &T::Id) -> impl Iterator<Item = &'a T> + '_ {
        self.dependents.get(id).into_iter().flatten().copied()
    }

    /// Walk in breadth-first order, excluding `start` and absent nodes.
    /// `max_depth` bounds shortest-path distance: 1 yields immediate neighbours,
    /// and 0 is unlimited.
    pub fn traverse(&self, start: &T::Id, direction: Direction, max_depth: u32) -> Vec<&'a T> {
        self.walk_from(start, direction, max_depth)
            .reached
            .into_iter()
            .filter(|(_, distance)| *distance > 0)
            .filter_map(|(id, _)| self.nodes.get(id).copied())
            .collect()
    }

    fn walk_from<'s>(
        &self,
        start: &'s T::Id,
        direction: Direction,
        max_depth: u32,
    ) -> BreadthFirstWalk<&'s T::Id>
    where
        'a: 's,
    {
        breadth_first_walk(
            [start],
            max_depth,
            |id| Ok::<_, Infallible>(self.neighbors(id, direction)),
            |id| *id == start || self.nodes.contains_key(*id),
        )
        .unwrap_or_else(|never| match never {})
    }

    /// Unfold the graph from `start` in `direction` into a tree, stopping at
    /// `max_depth`.
    ///
    /// Returns the occurrences of `start`'s neighbours; `start` itself is not in
    /// the result. A node reached by several paths occurs once per incoming
    /// edge, unfolded only under its breadth-first parent (ties follow
    /// neighbour order) and a reference elsewhere. `max_depth` counts edges
    /// from `start`, 0 being unlimited.
    pub fn expand(
        &self,
        start: &T::Id,
        direction: Direction,
        max_depth: u32,
    ) -> Vec<Expansion<'a, T>> {
        let parents = self.breadth_first_parents(start, direction, max_depth);
        self.expand_from(start, 1, max_depth, direction, &parents)
    }

    /// Each node within `max_depth` of `start`, mapped to the neighbour it is
    /// first reached from breadth-first, which puts it on a shortest path.
    fn breadth_first_parents(
        &self,
        start: &T::Id,
        direction: Direction,
        max_depth: u32,
    ) -> HashMap<&'a T::Id, &'a T::Id> {
        let Some(root) = self.nodes.get(start).copied().map(GraphNode::id) else {
            return HashMap::new();
        };
        self.walk_from(root, direction, max_depth).predecessors
    }

    /// Unfold the neighbours of `id` at `level`, descending only along
    /// `parents` edges until `max_depth`.
    fn expand_from(
        &self,
        id: &T::Id,
        level: u32,
        max_depth: u32,
        direction: Direction,
        parents: &HashMap<&'a T::Id, &'a T::Id>,
    ) -> Vec<Expansion<'a, T>> {
        self.neighbors(id, direction)
            .into_iter()
            .filter_map(|neighbor| self.nodes.get(neighbor).copied())
            .map(|node| {
                let reference = parents.get(node.id()).copied() != Some(id);
                let unfolds = !reference && (max_depth == 0 || level < max_depth);
                Expansion {
                    node,
                    level,
                    reference,
                    children: match unfolds {
                        true => {
                            self.expand_from(node.id(), level + 1, max_depth, direction, parents)
                        }
                        false => Vec::new(),
                    },
                }
            })
            .collect()
    }

    /// Validate that adding a dependency would not create a cycle
    pub fn validate_add_dependency(
        &self,
        from_id: &T::Id,
        to_id: &T::Id,
    ) -> Result<(), GraphError<T::Id>> {
        if !self.nodes.contains_key(from_id) {
            return Err(GraphError::NodeNotFound {
                id: from_id.clone(),
            });
        }
        if !self.nodes.contains_key(to_id) {
            return Err(GraphError::NodeNotFound { id: to_id.clone() });
        }

        // Check if adding this dependency would create a cycle
        // We simulate adding the edge and check for cycles
        if self.would_create_cycle(from_id, to_id) {
            return Err(GraphError::CycleDetected);
        }

        Ok(())
    }

    fn would_create_cycle(&self, from: &T::Id, to: &T::Id) -> bool {
        // Adding edge from -> to creates a cycle if there's already a path to -> from
        // In other words, if 'from' is reachable from 'to'
        self.is_reachable(to, from)
    }

    fn is_reachable(&self, start: &T::Id, target: &T::Id) -> bool {
        self.walk_from(start, Direction::Dependencies, 0)
            .reached
            .iter()
            .any(|(id, _)| *id == target)
    }

    /// Get all root nodes (nodes with no dependencies)
    pub fn get_roots(&self) -> Vec<&'a T> {
        self.nodes
            .values()
            .filter(|node| node.dependencies().next().is_none())
            .copied()
            .collect()
    }

    /// Every node that directly depends on `node_id`, sorted by id.
    pub fn get_dependents(&self, node_id: &T::Id) -> Vec<&'a T> {
        self.dependents_of(node_id).collect()
    }

    /// Every node that transitively depends on `node_id`.
    pub fn get_transitive_dependents(&self, node_id: &T::Id) -> Vec<&'a T> {
        self.traverse(node_id, Direction::Dependents, 0)
    }

    /// Every dependency reachable from `node_id`, excluding the node itself.
    pub fn get_transitive_dependencies(&self, node_id: &T::Id) -> Vec<&'a T> {
        self.traverse(node_id, Direction::Dependencies, 0)
    }

    /// Every node with neither dependencies nor dependents, in O(V + E).
    pub fn get_isolated_nodes(&self) -> Vec<&'a T> {
        self.nodes
            .values()
            .filter(|node| {
                node.dependencies().next().is_none() && !self.dependents.contains_key(node.id())
            })
            .copied()
            .collect()
    }

    /// Validate that the graph is a DAG; the only error is [`GraphError::CycleDetected`].
    pub fn validate_dag(&self) -> Result<(), GraphError<T::Id>> {
        // Check for cycles using DFS
        let mut visited = HashSet::new();
        let mut rec_stack = HashSet::new();

        for id in self.nodes.keys() {
            if !visited.contains(id) && self.has_cycle_dfs(id, &mut visited, &mut rec_stack) {
                return Err(GraphError::CycleDetected);
            }
        }

        Ok(())
    }

    fn has_cycle_dfs(
        &self,
        node: &T::Id,
        visited: &mut HashSet<T::Id>,
        rec_stack: &mut HashSet<T::Id>,
    ) -> bool {
        visited.insert(node.clone());
        rec_stack.insert(node.clone());

        if let Some(graph_node) = self.nodes.get(node) {
            for dep in graph_node.dependencies() {
                if !visited.contains(dep) {
                    if self.has_cycle_dfs(dep, visited, rec_stack) {
                        return true;
                    }
                } else if rec_stack.contains(dep) {
                    return true;
                }
            }
        }

        rec_stack.remove(node);
        false
    }

    /// Compute transitive reduction for a single node's dependencies.
    ///
    /// Returns the minimal set of dependencies that preserves reachability.
    /// An edge is kept only if it's not reachable through other edges.
    /// References to absent nodes are skipped.
    pub fn compute_transitive_reduction(&self, node_id: &T::Id) -> Vec<&'a T> {
        let Some(node) = self.nodes.get(node_id) else {
            return Vec::new();
        };

        let deps: Vec<&T::Id> = node.dependencies().collect();
        let mut kept = HashSet::new();

        // Keep only dependencies that are NOT reachable through other dependencies
        deps.iter()
            .copied()
            .filter(|dep| {
                // Check if this dep is reachable through other deps
                let other_deps: Vec<&T::Id> = deps.iter().filter(|d| *d != dep).copied().collect();

                // If dep is reachable from any other dep, it's redundant
                !other_deps.iter().any(|other| self.is_reachable(other, dep))
            })
            .filter(|dep| kept.insert(*dep))
            .filter_map(|dep| self.nodes.get(dep).copied())
            .collect()
    }

    /// Find shortest path between two nodes (excluding direct edge).
    ///
    /// Returns the shortest path that doesn't use the direct edge from `from` to `to`.
    /// Useful for reporting alternative paths when detecting redundant dependencies.
    ///
    /// Returns nodes along the path, or an empty vector if no path exists.
    /// References to absent nodes are skipped.
    pub fn find_shortest_path(&self, from: &T::Id, to: &T::Id) -> Vec<&'a T> {
        let Some(start) = self.nodes.get(from).copied() else {
            return Vec::new();
        };
        let walk = breadth_first_walk(
            start.dependencies().filter(|id| *id != to),
            0,
            |id| Ok::<_, Infallible>(self.neighbors(id, Direction::Dependencies)),
            |id| *id != from && self.nodes.contains_key(*id),
        )
        .unwrap_or_else(|never| match never {});
        let Some((mut current, _)) = walk.reached.iter().find(|(id, _)| *id == to).copied() else {
            return Vec::new();
        };
        let mut path = Vec::new();
        loop {
            if let Some(node) = self.nodes.get(current).copied() {
                path.push(node);
            }
            match walk.predecessors.get(current) {
                Some(parent) => current = parent,
                None => break,
            }
        }
        path.push(start);
        path.reverse();
        path
    }

    /// Find every direct edge that violates transitive reduction.
    ///
    /// Returns each edge `(from, to)` that is redundant because `to` is already
    /// reachable from `from` through another of `from`'s dependencies. This is
    /// exactly the property `jit validate` enforces at read time (built on
    /// [`compute_transitive_reduction`](Self::compute_transitive_reduction)),
    /// exposed as a pure query so the write path can reject a redundant edge
    /// before persisting it instead of surfacing the violation at a later
    /// `jit validate`. The result is sorted for deterministic reporting.
    /// References to absent nodes are skipped.
    pub fn find_redundant_edges(&self) -> Vec<(&'a T, &'a T)> {
        let mut redundant = Vec::new();
        for node in self.nodes.values() {
            let id = node.id();
            let reduced: HashSet<&T::Id> = self
                .compute_transitive_reduction(id)
                .into_iter()
                .map(GraphNode::id)
                .collect();
            for dep in node.dependencies() {
                if !reduced.contains(dep) {
                    if let Some(dependency) = self.nodes.get(dep).copied() {
                        redundant.push((*node, dependency));
                    }
                }
            }
        }
        redundant.sort_unstable_by(|(a, b), (c, d)| (a.id(), b.id()).cmp(&(c.id(), d.id())));
        redundant
    }
}

impl<'a, T: GraphNode> Expansion<'a, T> {
    /// How many occurrences each node id has across `forest`.
    ///
    /// A count above 1 marks a node shared between paths, the diamonds a
    /// dependency tree flags.
    pub fn occurrences(forest: &[Self]) -> HashMap<&'a T::Id, usize> {
        let mut counts: HashMap<&'a T::Id, usize> = HashMap::new();
        let mut stack: Vec<&Self> = forest.iter().collect();
        while let Some(occurrence) = stack.pop() {
            *counts.entry(occurrence.node.id()).or_insert(0) += 1;
            stack.extend(occurrence.children.iter());
        }
        counts
    }

    /// Rebuild this occurrence bottom-up in the caller's shape.
    ///
    /// `build` receives the occurrence and its already-built children. It lets
    /// a command project an expansion into a view type without walking the
    /// tree itself.
    pub fn fold<N>(&self, build: &impl Fn(&Self, Vec<N>) -> N) -> N {
        let children = self
            .children
            .iter()
            .map(|child| child.fold(build))
            .collect();
        build(self, children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Dummy node type for testing generic graph functionality
    #[derive(Debug, Clone)]
    struct TestNode {
        id: String,
        deps: Vec<String>,
    }

    impl TestNode {
        fn new(id: &str, deps: Vec<&str>) -> Self {
            Self {
                id: id.to_string(),
                deps: deps.iter().map(|s| s.to_string()).collect(),
            }
        }
    }

    impl GraphNode for TestNode {
        type Id = String;

        fn id(&self) -> &String {
            &self.id
        }

        fn dependencies(&self) -> impl Iterator<Item = &String> + '_ {
            self.deps.iter()
        }
    }

    // Tests with generic TestNode type
    #[test]
    fn test_generic_graph_with_test_nodes() {
        let node1 = TestNode::new("A", vec![]);
        let node2 = TestNode::new("B", vec!["A"]);
        let node3 = TestNode::new("C", vec!["B"]);

        let nodes = vec![&node1, &node2, &node3];
        let graph = DependencyGraph::new(&nodes);

        // C -> B -> A chain exists, so adding C -> A is OK (redundant but valid)
        assert!(graph
            .validate_add_dependency(&"C".to_string(), &"A".to_string())
            .is_ok());
        // But A -> C would create a cycle: A -> C -> B -> A
        assert_eq!(
            graph.validate_add_dependency(&"A".to_string(), &"C".to_string()),
            Err(GraphError::CycleDetected)
        );
    }

    #[test]
    fn test_generic_graph_roots() {
        let node1 = TestNode::new("root1", vec![]);
        let node2 = TestNode::new("dep", vec!["root1"]);
        let node3 = TestNode::new("root2", vec![]);

        let nodes = vec![&node1, &node2, &node3];
        let graph = DependencyGraph::new(&nodes);

        let roots = graph.get_roots();
        assert_eq!(roots.len(), 2);
        assert!(roots.iter().any(|n| n.id() == "root1"));
        assert!(roots.iter().any(|n| n.id() == "root2"));
    }

    #[test]
    fn test_generic_graph_cycle_detection() {
        let mut node1 = TestNode::new("A", vec![]);
        let mut node2 = TestNode::new("B", vec![]);
        node1.deps.push("B".to_string());
        node2.deps.push("A".to_string());

        let nodes = vec![&node1, &node2];
        let graph = DependencyGraph::new(&nodes);

        assert_eq!(graph.validate_dag(), Err(GraphError::CycleDetected));
    }

    // Tests with Issue type (existing functionality)
    #[test]
    fn test_validate_add_dependency_success() {
        let issue1 = crate::test_utils::fixture_issue("Issue 1".to_string(), "Desc".to_string());
        let issue2 = crate::test_utils::fixture_issue("Issue 2".to_string(), "Desc".to_string());

        let issues = vec![&issue1, &issue2];
        let graph = DependencyGraph::new(&issues);

        assert!(graph
            .validate_add_dependency(&issue1.id, &issue2.id)
            .is_ok());
    }

    #[test]
    fn test_validate_add_dependency_with_nonexistent_issue() {
        let issue1 = crate::test_utils::fixture_issue("Issue 1".to_string(), "Desc".to_string());

        let issues = vec![&issue1];
        let graph = DependencyGraph::new(&issues);

        let missing = crate::test_utils::issue_id(1);
        let result = graph.validate_add_dependency(&issue1.id, &missing);
        assert_eq!(
            result,
            Err(GraphError::NodeNotFound {
                id: missing.clone()
            })
        );
        assert_eq!(
            graph.validate_add_dependency(&missing, &issue1.id),
            Err(GraphError::NodeNotFound { id: missing })
        );
    }

    #[test]
    fn test_validate_add_dependency_detects_direct_cycle() {
        let mut issue1 =
            crate::test_utils::fixture_issue("Issue 1".to_string(), "Desc".to_string());
        let issue2 = crate::test_utils::fixture_issue("Issue 2".to_string(), "Desc".to_string());

        // issue1 depends on issue2
        issue1.dependencies.push(issue2.id.clone());

        let issues = vec![&issue1, &issue2];
        let graph = DependencyGraph::new(&issues);

        // Trying to make issue2 depend on issue1 would create a cycle
        let result = graph.validate_add_dependency(&issue2.id, &issue1.id);
        assert_eq!(result, Err(GraphError::CycleDetected));
    }

    #[test]
    fn test_validate_add_dependency_detects_indirect_cycle() {
        let mut issue1 =
            crate::test_utils::fixture_issue("Issue 1".to_string(), "Desc".to_string());
        let mut issue2 =
            crate::test_utils::fixture_issue("Issue 2".to_string(), "Desc".to_string());
        let issue3 = crate::test_utils::fixture_issue("Issue 3".to_string(), "Desc".to_string());

        // issue1 -> issue2 -> issue3
        issue1.dependencies.push(issue2.id.clone());
        issue2.dependencies.push(issue3.id.clone());

        let issues = vec![&issue1, &issue2, &issue3];
        let graph = DependencyGraph::new(&issues);

        // Trying to make issue3 depend on issue1 would create a cycle
        let result = graph.validate_add_dependency(&issue3.id, &issue1.id);
        assert_eq!(result, Err(GraphError::CycleDetected));
    }

    #[test]
    fn test_get_roots_returns_issues_with_no_dependencies() {
        let issue1 = crate::test_utils::fixture_issue("Root 1".to_string(), "Desc".to_string());
        let mut issue2 =
            crate::test_utils::fixture_issue("Dependent".to_string(), "Desc".to_string());
        let issue3 = crate::test_utils::fixture_issue("Root 2".to_string(), "Desc".to_string());

        issue2.dependencies.push(issue1.id.clone());

        let issues = vec![&issue1, &issue2, &issue3];
        let graph = DependencyGraph::new(&issues);

        let roots = graph.get_roots();
        assert_eq!(roots.len(), 2);
        assert!(roots.iter().any(|i| i.id == issue1.id));
        assert!(roots.iter().any(|i| i.id == issue3.id));
    }

    #[test]
    fn test_validate_dag_success_for_valid_graph() {
        let issue1 = crate::test_utils::fixture_issue("Issue 1".to_string(), "Desc".to_string());
        let mut issue2 =
            crate::test_utils::fixture_issue("Issue 2".to_string(), "Desc".to_string());
        let mut issue3 =
            crate::test_utils::fixture_issue("Issue 3".to_string(), "Desc".to_string());

        issue2.dependencies.push(issue1.id.clone());
        issue3.dependencies.push(issue2.id.clone());

        let issues = vec![&issue1, &issue2, &issue3];
        let graph = DependencyGraph::new(&issues);

        assert!(graph.validate_dag().is_ok());
    }

    #[test]
    fn test_validate_dag_detects_cycle() {
        let mut issue1 =
            crate::test_utils::fixture_issue("Issue 1".to_string(), "Desc".to_string());
        let mut issue2 =
            crate::test_utils::fixture_issue("Issue 2".to_string(), "Desc".to_string());

        issue1.dependencies.push(issue2.id.clone());
        issue2.dependencies.push(issue1.id.clone());

        let issues = vec![&issue1, &issue2];
        let graph = DependencyGraph::new(&issues);

        assert_eq!(graph.validate_dag(), Err(GraphError::CycleDetected));
    }

    #[test]
    fn test_find_shortest_path_returns_alternative_nodes_in_order() {
        let a = TestNode::new("A", vec!["C", "B"]);
        let b = TestNode::new("B", vec!["C"]);
        let c = TestNode::new("C", vec![]);
        let graph = DependencyGraph::new(&[&a, &b, &c]);

        let path = graph.find_shortest_path(&"A".to_string(), &"C".to_string());

        assert_eq!(
            path.iter()
                .map(|node| node.id().as_str())
                .collect::<Vec<_>>(),
            ["A", "B", "C"]
        );
    }

    #[test]
    fn test_graph_queries_skip_absent_nodes() {
        let a = TestNode::new("A", vec!["B", "missing"]);
        let b = TestNode::new("B", vec!["missing"]);
        let graph = DependencyGraph::new(&[&a, &b]);

        assert_eq!(
            graph
                .compute_transitive_reduction(&"A".to_string())
                .iter()
                .map(|node| node.id().as_str())
                .collect::<Vec<_>>(),
            ["B"]
        );
        assert!(graph
            .compute_transitive_reduction(&"missing".to_string())
            .is_empty());
        assert!(graph
            .find_shortest_path(&"A".to_string(), &"missing".to_string())
            .is_empty());
        assert!(graph
            .find_shortest_path(&"missing".to_string(), &"A".to_string())
            .is_empty());
        assert!(graph.find_redundant_edges().is_empty());
    }

    #[test]
    fn test_compute_transitive_reduction_simple() {
        // A→B, A→C, B→C
        // Should keep only A→B and B→C
        let a = TestNode::new("A", vec!["B", "C"]);
        let b = TestNode::new("B", vec!["C"]);
        let c = TestNode::new("C", vec![]);

        let graph = DependencyGraph::new(&[&a, &b, &c]);
        let reduced_deps = graph
            .compute_transitive_reduction(&"A".to_string())
            .into_iter()
            .map(|node| node.id().as_str())
            .collect::<HashSet<_>>();

        // A should only depend on B (not C)
        assert_eq!(reduced_deps.len(), 1);
        assert!(reduced_deps.contains("B"));
        assert!(!reduced_deps.contains("C"));
    }

    #[test]
    fn test_compute_transitive_reduction_no_redundancy() {
        // A→B, A→C (parallel, no transitive path)
        let a = TestNode::new("A", vec!["B", "C"]);
        let b = TestNode::new("B", vec![]);
        let c = TestNode::new("C", vec![]);

        let graph = DependencyGraph::new(&[&a, &b, &c]);
        let reduced_deps = graph
            .compute_transitive_reduction(&"A".to_string())
            .into_iter()
            .map(|node| node.id().as_str())
            .collect::<HashSet<_>>();

        // Both dependencies should remain
        assert_eq!(reduced_deps.len(), 2);
        assert!(reduced_deps.contains("B"));
        assert!(reduced_deps.contains("C"));
    }

    #[test]
    fn test_compute_transitive_reduction_complex() {
        // A→B, A→C, A→D, B→D, C→D
        // Should keep only A→B and A→C (remove A→D)
        let a = TestNode::new("A", vec!["B", "C", "D"]);
        let b = TestNode::new("B", vec!["D"]);
        let c = TestNode::new("C", vec!["D"]);
        let d = TestNode::new("D", vec![]);

        let graph = DependencyGraph::new(&[&a, &b, &c, &d]);
        let reduced_deps = graph
            .compute_transitive_reduction(&"A".to_string())
            .into_iter()
            .map(|node| node.id().as_str())
            .collect::<HashSet<_>>();

        // A should depend on B and C, but not D
        assert_eq!(reduced_deps.len(), 2);
        assert!(reduced_deps.contains("B"));
        assert!(reduced_deps.contains("C"));
        assert!(!reduced_deps.contains("D"));
    }

    // Tests for depth-bounded traversal and expansion

    fn ids(nodes: &[&TestNode]) -> Vec<String> {
        nodes.iter().map(|node| node.id().to_string()).collect()
    }

    fn sorted_ids(nodes: &[&TestNode]) -> Vec<String> {
        let mut ids = ids(nodes);
        ids.sort();
        ids
    }

    /// A → B → C → D chain plus a shortcut A → C, exercising depth bounds and
    /// the shared node C.
    fn chain_with_shortcut() -> (TestNode, TestNode, TestNode, TestNode) {
        (
            TestNode::new("A", vec!["B", "C"]),
            TestNode::new("B", vec!["C"]),
            TestNode::new("C", vec!["D"]),
            TestNode::new("D", vec![]),
        )
    }

    #[test]
    fn test_traverse_skips_edges_to_absent_nodes() {
        let a = TestNode::new("A", vec!["missing", "B"]);
        let b = TestNode::new("B", vec![]);
        let graph = DependencyGraph::new(&[&a, &b]);

        assert_eq!(
            ids(&graph.traverse(&"A".to_string(), Direction::Dependencies, 0)),
            vec!["B"]
        );
    }

    #[test]
    fn test_traverse_unknown_start_returns_nothing() {
        let a = TestNode::new("A", vec![]);
        let graph = DependencyGraph::new(&[&a]);

        assert!(graph
            .traverse(&"nonexistent".to_string(), Direction::Dependencies, 0)
            .is_empty());
    }

    #[test]
    fn test_expand_unfolds_shared_node_once_and_references_it_elsewhere() {
        let (a, b, c, d) = chain_with_shortcut();
        let graph = DependencyGraph::new(&[&a, &b, &c, &d]);

        let forest = graph.expand(&"A".to_string(), Direction::Dependencies, 0);
        // A's neighbours, in declaration order.
        assert_eq!(
            forest.iter().map(|e| e.node.id()).collect::<Vec<_>>(),
            vec!["B", "C"]
        );
        assert!(forest.iter().all(|e| e.level == 1));
        // C is unfolded at its shortest occurrence, directly under A; under B
        // it is a reference, so D occurs once.
        let (b, c) = (&forest[0], &forest[1]);
        assert!(!c.reference && c.children.len() == 1);
        assert!(b.children[0].reference && b.children[0].children.is_empty());
        let counts = Expansion::occurrences(&forest);
        assert_eq!(counts.get(&"C".to_string()), Some(&2));
        assert_eq!(counts.get(&"D".to_string()), Some(&1));
    }

    #[test]
    fn test_expand_stops_at_depth_bound() {
        let (a, b, c, d) = chain_with_shortcut();
        let graph = DependencyGraph::new(&[&a, &b, &c, &d]);

        let forest = graph.expand(&"A".to_string(), Direction::Dependencies, 1);
        assert_eq!(forest.len(), 2);
        assert!(forest.iter().all(|e| e.children.is_empty()));

        let forest = graph.expand(&"A".to_string(), Direction::Dependencies, 2);
        let b_node = forest.iter().find(|e| e.node.id() == "B").unwrap();
        assert_eq!(b_node.children.len(), 1);
        assert_eq!(b_node.children[0].node.id(), "C");
        assert_eq!(b_node.children[0].level, 2);
        assert!(b_node.children[0].children.is_empty());
    }

    #[test]
    fn test_expand_fold_rebuilds_tree_bottom_up() {
        let (a, b, c, d) = chain_with_shortcut();
        let graph = DependencyGraph::new(&[&a, &b, &c, &d]);

        let render = |occurrence: &Expansion<TestNode>, children: Vec<String>| {
            let mark = if occurrence.reference { "*" } else { "" };
            let (id, level) = (occurrence.node.id(), occurrence.level);
            format!("{id}@{level}{mark}{}", children.join(""))
        };
        let rendered: Vec<String> = graph
            .expand(&"A".to_string(), Direction::Dependencies, 0)
            .iter()
            .map(|expansion| expansion.fold(&render))
            .collect();

        assert_eq!(rendered, vec!["B@1C@2*", "C@1D@2"]);
    }

    /// Random DAG: node `i` may only depend on nodes `< i`, so `edges[i]` is the
    /// mask of admissible predecessors, keeping the graph acyclic by construction.
    fn dag_from_masks(masks: &[u32]) -> Vec<TestNode> {
        masks
            .iter()
            .enumerate()
            .map(|(index, mask)| {
                let deps: Vec<String> = (0..index)
                    .filter(|earlier| mask & (1 << earlier) != 0)
                    .map(|earlier| earlier.to_string())
                    .collect();
                TestNode {
                    id: index.to_string(),
                    deps,
                }
            })
            .collect()
    }

    proptest::proptest! {
        /// On any DAG and depth bound, every node within the bound is unfolded
        /// exactly once, at its shortest distance from the root; every other
        /// occurrence is a childless reference; and the tree has at most one
        /// occurrence per node plus one per edge within the bound.
        #[test]
        fn test_expand_unfolds_each_node_once_at_its_distance_over_arbitrary_dags(
            masks in proptest::collection::vec(0u32..128, 1..8),
            max_depth in 0u32..5,
        ) {
            let nodes = dag_from_masks(&masks);
            let refs: Vec<&TestNode> = nodes.iter().collect();
            let graph = DependencyGraph::new(&refs);
            let within = |distance: u32| max_depth == 0 || distance <= max_depth;

            for start in &nodes {
                // Reference distances by relaxation, independent of visit order.
                let mut distance: HashMap<&str, u32> = HashMap::from([(start.id.as_str(), 0)]);
                for _ in 0..nodes.len() {
                    for node in &nodes {
                        if let Some(&d) = distance.get(node.id.as_str()) {
                            for dep in &node.deps {
                                let entry = distance.entry(dep.as_str()).or_insert(d + 1);
                                *entry = (*entry).min(d + 1);
                            }
                        }
                    }
                }
                distance.retain(|_, d| *d > 0 && within(*d));
                let edges_in_bound: usize = nodes
                    .iter()
                    .filter(|n| n.id == start.id || distance.get(n.id.as_str()).is_some_and(|&d| within(d + 1)))
                    .map(|n| n.deps.len())
                    .sum();

                let forest = graph.expand(start.id(), Direction::Dependencies, max_depth);
                let mut unfolded: HashMap<&str, u32> = HashMap::new();
                let mut occurrences = 0;
                let mut stack: Vec<&Expansion<TestNode>> = forest.iter().collect();
                while let Some(occurrence) = stack.pop() {
                    occurrences += 1;
                    if occurrence.reference {
                        proptest::prop_assert!(occurrence.children.is_empty());
                    } else {
                        proptest::prop_assert!(
                            unfolded.insert(occurrence.node.id(), occurrence.level).is_none()
                        );
                    }
                    stack.extend(&occurrence.children);
                }
                proptest::prop_assert_eq!(&unfolded, &distance);
                proptest::prop_assert!(occurrences <= distance.len() + edges_in_bound);
            }
        }

        /// Every reverse-index query equals its definition over the input edges:
        /// direct dependents list the node, and
        /// an isolated node has no edge at either end.
        #[test]
        fn test_dependents_index_queries_equal_their_definitions_over_arbitrary_dags(
            masks in proptest::collection::vec(0u32..128, 0..8),
        ) {
            let nodes = dag_from_masks(&masks);
            let refs: Vec<&TestNode> = nodes.iter().collect();
            let graph = DependencyGraph::new(&refs);
            let defined = |keep: &dyn Fn(&TestNode) -> bool| -> Vec<String> {
                nodes.iter().filter(|n| keep(n)).map(|n| n.id.clone()).collect()
            };

            for node in &nodes {
                proptest::prop_assert_eq!(
                    sorted_ids(&graph.get_dependents(node.id())),
                    defined(&|n| n.deps.contains(&node.id))
                );
            }
            proptest::prop_assert_eq!(
                sorted_ids(&graph.get_isolated_nodes()),
                defined(&|n| n.deps.is_empty() && !nodes.iter().any(|m| m.deps.contains(&n.id)))
            );
        }

        #[test]
        fn test_graph_queries_borrow_nodes_from_the_input_set(
            masks in proptest::collection::vec(0u32..128, 1..8),
        ) {
            let nodes = dag_from_masks(&masks);
            let refs: Vec<&TestNode> = nodes.iter().collect();
            let graph = DependencyGraph::new(&refs);
            let belongs_to_input = |node: &TestNode| refs.iter().any(|input| std::ptr::eq(*input, node));

            for node in &nodes {
                for dependency in graph.compute_transitive_reduction(node.id()) {
                    proptest::prop_assert!(belongs_to_input(dependency));
                }
                for target in &nodes {
                    for step in graph.find_shortest_path(node.id(), target.id()) {
                        proptest::prop_assert!(belongs_to_input(step));
                    }
                }
            }
            for (from, to) in graph.find_redundant_edges() {
                proptest::prop_assert!(belongs_to_input(from));
                proptest::prop_assert!(belongs_to_input(to));
            }
        }

        /// A DAG built with only backward edges has no cycle, whatever the mask.
        #[test]
        fn prop_find_keyed_cycle_reports_none_for_dags(
            masks in proptest::collection::vec(0u32..128, 1..8),
        ) {
            let nodes = dag_from_masks(&masks);
            let adjacency: Vec<(String, Vec<String>)> = nodes
                .into_iter()
                .map(|node| (node.id, node.deps))
                .collect();
            proptest::prop_assert_eq!(find_keyed_cycle(&adjacency), None);
        }
    }

    #[cfg(test)]
    mod traversal_tests {
        use super::*;

        #[test]
        fn test_walk_deduplicates_seeds_and_edges_and_preserves_first_predecessors() {
            let adjacency = [vec![1, 2, 2], vec![2, 3], vec![0], vec![]];
            let mut loaded = Vec::new();
            let walk = breadth_first_walk(
                [0, 1, 0],
                0,
                |id| {
                    loaded.push(*id);
                    Ok::<_, std::convert::Infallible>(adjacency[*id].clone())
                },
                |_| true,
            )
            .unwrap();
            assert_eq!(walk.reached, [(0, 0), (1, 0), (2, 1), (3, 1)]);
            assert_eq!(walk.predecessors, HashMap::from([(2, 0), (3, 1)]));
            assert_eq!(loaded, [0, 1, 2, 3]);
        }

        #[test]
        fn test_walk_rejected_nodes_are_neither_reached_nor_expanded() {
            let mut loaded = Vec::new();
            let walk = breadth_first_walk(
                [0, 3],
                0,
                |id| {
                    loaded.push(*id);
                    Ok::<_, std::convert::Infallible>(vec![1])
                },
                |id| ![1, 3].contains(id),
            )
            .unwrap();
            assert_eq!(walk.reached, [(0, 0)]);
            assert!(walk.predecessors.is_empty());
            assert_eq!(loaded, [0]);
        }

        #[test]
        fn test_walk_returns_first_neighbour_error_without_loading_later_nodes() {
            let mut loaded = Vec::new();
            let result = breadth_first_walk(
                [0, 1],
                0,
                |id| {
                    loaded.push(*id);
                    match id {
                        0 => Ok(vec![2]),
                        _ => Err(*id),
                    }
                },
                |_| true,
            );
            assert!(matches!(result, Err(1)));
            assert_eq!(loaded, [0, 1]);
        }

        #[test]
        fn test_walk_does_not_load_neighbours_at_the_distance_bound() {
            let walk = breadth_first_walk(
                [0],
                1,
                |id| {
                    if *id == 0 {
                        Ok(vec![1])
                    } else {
                        Err("past bound")
                    }
                },
                |_| true,
            )
            .unwrap();
            assert_eq!(walk.reached, [(0, 0), (1, 1)]);
        }

        #[test]
        fn test_walk_empty_seeds_do_not_load_neighbours() {
            let walk = breadth_first_walk(
                [],
                0,
                |_: &u8| Err::<Vec<u8>, _>("unexpected load"),
                |_| true,
            )
            .unwrap();
            assert!(walk.reached.is_empty());
            assert!(walk.predecessors.is_empty());
        }

        proptest::proptest! {
            #[test]
            fn test_walk_matches_reference_distances_in_both_directions(
                masks in proptest::collection::vec(0u32..128, 1..8),
                max_depth in 0u32..9,
            ) {
                let nodes = dag_from_masks(&masks);
                let refs: Vec<_> = nodes.iter().collect();
                let graph = DependencyGraph::new(&refs);
                let n = nodes.len();
                let mut distances = vec![vec![n; n]; n];
                for (i, node) in nodes.iter().enumerate() {
                    distances[i][i] = 0;
                    for dependency in &node.deps {
                        distances[i][dependency.parse::<usize>().unwrap()] = 1;
                    }
                }
                for via in 0..n {
                    for from in 0..n {
                        for to in 0..n {
                            distances[from][to] = distances[from][to]
                                .min(distances[from][via] + distances[via][to]);
                        }
                    }
                }

                for (source, node) in nodes.iter().enumerate() {
                    for direction in [Direction::Dependencies, Direction::Dependents] {
                        let reference: HashMap<_, _> = nodes.iter().enumerate()
                            .filter_map(|(target, node)| {
                                let distance = match direction {
                                    Direction::Dependencies => distances[source][target],
                                    Direction::Dependents => distances[target][source],
                                };
                                (target != source && distance < n)
                                    .then_some((node.id.as_str(), distance as u32))
                            }).collect();
                        let walk = graph.walk_from(node.id(), direction, 0);
                        let actual: HashMap<_, _> = walk.reached.iter()
                            .filter(|(_, distance)| *distance > 0)
                            .map(|(id, distance)| (id.as_str(), *distance)).collect();
                        proptest::prop_assert_eq!(walk.reached.len(), reference.len() + 1);
                        proptest::prop_assert_eq!(&actual, &reference);
                        proptest::prop_assert_eq!(walk.predecessors.len(), reference.len());
                        for (id, parent) in &walk.predecessors {
                            let distance = |id: &String| if id == node.id() { 0 } else { actual[id.as_str()] };
                            proptest::prop_assert_eq!(distance(id), distance(parent) + 1);
                            proptest::prop_assert!(graph.neighbors(parent, direction).contains(id));
                        }
                        let closure = match direction {
                            Direction::Dependencies => graph.get_transitive_dependencies(node.id()),
                            Direction::Dependents => graph.get_transitive_dependents(node.id()),
                        };
                        proptest::prop_assert_eq!(
                            closure.iter().map(|node| node.id.as_str()).collect::<HashSet<_>>(),
                            actual.keys().copied().collect::<HashSet<_>>()
                        );
                        let bounded_walk = graph.walk_from(node.id(), direction, max_depth);
                        let expected_distances: HashMap<_, _> = reference.iter()
                            .filter(|(_, distance)| max_depth == 0 || **distance <= max_depth)
                            .map(|(&id, &distance)| (id, distance)).collect();
                        let bounded_distances: HashMap<_, _> = bounded_walk.reached.iter()
                            .filter(|(_, distance)| *distance > 0)
                            .map(|(id, distance)| (id.as_str(), *distance)).collect();
                        proptest::prop_assert_eq!(bounded_walk.reached.len(), expected_distances.len() + 1);
                        proptest::prop_assert_eq!(bounded_distances, expected_distances);
                        let bounded = graph.traverse(node.id(), direction, max_depth);
                        let expected: HashSet<_> = reference.iter()
                            .filter(|(_, distance)| max_depth == 0 || **distance <= max_depth)
                            .map(|(&id, _)| id).collect();
                        proptest::prop_assert_eq!(bounded.len(), expected.len());
                        proptest::prop_assert_eq!(
                            bounded.iter().map(|node| node.id.as_str()).collect::<HashSet<_>>(),
                            expected
                        );
                    }
                }
            }
        }

        #[test]
        fn test_traverse_dependencies_respects_depth_bound() {
            let (a, b, c, d) = chain_with_shortcut();
            let graph = DependencyGraph::new(&[&a, &b, &c, &d]);

            assert_eq!(
                sorted_ids(&graph.traverse(&"A".to_string(), Direction::Dependencies, 2)),
                vec!["B", "C", "D"]
            );
        }
    }
}
