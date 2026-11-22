//! Dependency graph operations and validation.
//!
//! Provides DAG enforcement, cycle detection, and graph traversal operations.
//!
//! The graph module provides a generic `DependencyGraph<T>` that works with any
//! type implementing the `GraphNode` trait. This allows the same DAG algorithms
//! to be used for issues, tasks, packages, or any other dependency relationships.

use std::collections::{hash_map::Entry, HashMap, HashSet, VecDeque};
use std::convert::Infallible;
use std::hash::Hash;
use thiserror::Error;

pub mod cycle;
pub mod hierarchy;
pub mod keyed;

pub use keyed::keyed_topological_order;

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
    /// The dependency graph has a cycle. `path` is closed: consecutive ids
    /// are edges and the first id repeats as the last.
    #[error("Dependency cycle: {}", render_path(path))]
    CycleDetected { path: Vec<Id> },
    /// Identity of a reference to an absent node.
    #[error("Node not found: {id}")]
    NodeNotFound { id: Id },
}

fn render_path<Id: std::fmt::Display>(path: &[Id]) -> String {
    path.iter()
        .map(Id::to_string)
        .collect::<Vec<_>>()
        .join(" → ")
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

/// Redundancy attributable to one requested edge in a batch with a common source.
#[derive(Debug)]
pub(crate) struct DependencyAddEffect<Id> {
    /// A path from the source to the requested target through edges the
    /// published graph keeps; `None` when the edge is not implied.
    pub implied_by: Option<Vec<Id>>,
    /// Existing direct edges bypassed through this target; empty for an
    /// implied target, which writes nothing.
    pub shadowed: Vec<(Id, Id)>,
}

/// The effect of a cycle-valid edge, or the error for that edge.
pub(crate) type DependencyAddResult<Id> = Result<DependencyAddEffect<Id>, GraphError<Id>>;

/// The nodes reached by more than one edge from a node with direct
/// dependencies `direct`, each walk seed mapped to the direct dependency it
/// leaves from.
struct WalkBeyond<'a, Id> {
    via: HashMap<&'a Id, &'a Id>,
    walk: BreadthFirstWalk<&'a Id>,
}

impl<'a, Id: Eq + Hash> WalkBeyond<'a, Id> {
    fn new<F>(direct: impl IntoIterator<Item = &'a Id>, dependencies: &impl Fn(&Id) -> F) -> Self
    where
        F: IntoIterator<Item = &'a Id>,
    {
        let mut via = HashMap::new();
        let mut seeds = Vec::new();
        for direct in direct {
            for next in dependencies(direct) {
                if let Entry::Vacant(entry) = via.entry(next) {
                    entry.insert(direct);
                    seeds.push(next);
                }
            }
        }
        let walk = breadth_first_walk(
            seeds,
            0,
            |id| Ok::<_, Infallible>(dependencies(id)),
            |_| true,
        )
        .unwrap_or_else(|never| match never {});
        Self { via, walk }
    }

    fn reaches(&self, target: &Id) -> bool {
        self.via.contains_key(target) || self.walk.predecessors.contains_key(target)
    }

    /// The walk's path from `source` to `target`, when the walk reached it.
    fn path(&self, source: &'a Id, target: &'a Id) -> Option<Vec<Id>>
    where
        Id: Clone,
    {
        let mut path = vec![target];
        while let Some(&previous) = self.walk.predecessors.get(path[path.len() - 1]) {
            path.push(previous);
        }
        let direct = self.via.get(path[path.len() - 1])?;
        path.extend([*direct, source]);
        Some(path.into_iter().rev().cloned().collect())
    }
}

/// Effects in request order, over present adjacency in both directions.
/// Targets must be distinct new edges with present endpoints.
pub(crate) fn dependency_add_effects<'a, Id, F, R>(
    source: &'a Id,
    targets: &[&'a Id],
    dependencies: impl Fn(&Id) -> F,
    dependents: impl Fn(&Id) -> R,
) -> Vec<DependencyAddResult<Id>>
where
    Id: Clone + Eq + Hash,
    F: IntoIterator<Item = &'a Id>,
    R: IntoIterator<Item = &'a Id>,
{
    if targets.is_empty() {
        return Vec::new();
    }
    // A target is implied when a path longer than one edge reaches it in the
    // candidate graph, which holds every requested edge.
    let candidate = WalkBeyond::new(
        dependencies(source)
            .into_iter()
            .chain(targets.iter().copied()),
        &dependencies,
    );
    let implied: Vec<bool> = targets
        .iter()
        .map(|target| candidate.reaches(target))
        .collect();

    // Index the existing edges that a path through the source could bypass.
    let ancestors = breadth_first_walk(
        [source],
        0,
        |id| Ok::<_, Infallible>(dependents(id)),
        |_| true,
    )
    .unwrap_or_else(|never| match never {});
    let mut parents_by_target = HashMap::<_, Vec<_>>::new();
    for (parent, _) in ancestors.reached {
        for endpoint in dependencies(parent) {
            parents_by_target.entry(endpoint).or_default().push(parent);
        }
    }
    let shadows: Vec<_> = targets
        .iter()
        .zip(&implied)
        .map(|(&target, &implied)| {
            let closure = dependency_add_order(source, target, &dependencies)?;
            Ok(if implied {
                Vec::new()
            } else {
                closure
                    .into_iter()
                    .flat_map(|endpoint| {
                        parents_by_target
                            .get(endpoint)
                            .into_iter()
                            .flatten()
                            .map(|&parent| (parent.clone(), endpoint.clone()))
                    })
                    .collect()
            })
        })
        .collect();

    // Every implied target stays reachable through the source's surviving and
    // added direct dependencies, so its path is drawn from those alone.
    let dropped: HashSet<&Id> = shadows
        .iter()
        .flatten()
        .flatten()
        .filter(|(from, _)| from == source)
        .map(|(_, to)| to)
        .collect();
    let published = WalkBeyond::new(
        dependencies(source)
            .into_iter()
            .filter(|direct| !dropped.contains(direct))
            .chain(
                targets
                    .iter()
                    .zip(&implied)
                    .filter(|(_, implied)| !**implied)
                    .map(|(target, _)| *target),
            ),
        &dependencies,
    );
    targets
        .iter()
        .zip(implied)
        .zip(shadows)
        .map(|((target, implied), shadowed)| {
            shadowed.map(|shadowed| DependencyAddEffect {
                implied_by: implied.then(|| published.path(source, target)).flatten(),
                shadowed,
            })
        })
        .collect()
}

/// A successful cycle check enumerates the requested target's entire closure.
fn dependency_add_order<'a, Id, F>(
    from: &'a Id,
    to: &'a Id,
    dependencies: impl Fn(&Id) -> F,
) -> Result<Vec<&'a Id>, GraphError<Id>>
where
    Id: Clone + Eq + Hash,
    F: IntoIterator<Item = &'a Id>,
{
    cycle::topological_order([to], |id| {
        (id == from)
            .then_some(to)
            .into_iter()
            .chain(dependencies(id))
    })
    .map_err(cycle_error)
}

/// Generic dependency graph with cycle detection and traversal
///
/// Provides DAG enforcement and graph operations for any type implementing `GraphNode`.
/// All methods are pure functions that do not modify the graph structure.
pub struct DependencyGraph<'a, T: GraphNode> {
    nodes: HashMap<T::Id, &'a T>,
    /// Reverse edges, distinct and in dependent id order.
    dependents: HashMap<&'a T::Id, Vec<&'a T>>,
    /// Node ids in the order given to [`new`](Self::new), the detector's seed
    /// order.
    input_order: Vec<&'a T::Id>,
}

impl<'a, T: GraphNode> DependencyGraph<'a, T> {
    /// Create a new dependency graph from a list of nodes, building its
    /// reverse index in linear time for id-ordered input.
    pub fn new(nodes: &[&'a T]) -> Self {
        let (input_order, nodes_map): (Vec<&'a T::Id>, HashMap<T::Id, &'a T>) = nodes
            .iter()
            .map(|node| (node.id(), (node.id().clone(), *node)))
            .unzip();
        let mut dependents: HashMap<&'a T::Id, Vec<&'a T>> = HashMap::new();
        // Capture order is id order, so its reverse lists already have their
        // traversal order. A repeated id takes its last record.
        for node in nodes
            .iter()
            .copied()
            .filter(|node| std::ptr::eq(nodes_map[node.id()], *node))
        {
            for target in node.dependencies() {
                dependents.entry(target).or_default().push(node);
            }
        }
        dependents.values_mut().for_each(|list| {
            if !list.is_sorted_by_key(|node| node.id()) {
                list.sort_unstable_by_key(|node| node.id());
            }
            list.dedup_by_key(|node| node.id());
        });

        Self {
            nodes: nodes_map,
            dependents,
            input_order,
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
    pub(crate) fn dependents_of(&self, id: &T::Id) -> impl Iterator<Item = &'a T> + '_ {
        self.dependents.get(id).into_iter().flatten().copied()
    }

    pub(crate) fn get(&self, id: &T::Id) -> Option<&'a T> {
        self.nodes.get(id).copied()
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
        let mut pending: Vec<_> = self
            .neighbors(id, direction)
            .into_iter()
            .rev()
            .filter_map(|neighbor| self.nodes.get(neighbor).copied())
            .map(|node| {
                (
                    node,
                    level,
                    parents.get(node.id()).copied() != Some(id),
                    None,
                )
            })
            .collect();
        let mut forest = Vec::new();
        while let Some((node, level, reference, child_start)) = pending.pop() {
            if let Some(child_start) = child_start {
                let children = forest.split_off(child_start);
                forest.push(Expansion {
                    node,
                    level,
                    reference,
                    children,
                });
            } else if !reference && (max_depth == 0 || level < max_depth) {
                pending.push((node, level, reference, Some(forest.len())));
                pending.extend(
                    self.neighbors(node.id(), direction)
                        .into_iter()
                        .rev()
                        .filter_map(|neighbor| self.nodes.get(neighbor).copied())
                        .map(|child| {
                            (
                                child,
                                level + 1,
                                parents.get(child.id()).copied() != Some(node.id()),
                                None,
                            )
                        }),
                );
            } else {
                forest.push(Expansion {
                    node,
                    level,
                    reference,
                    children: Vec::new(),
                });
            }
        }
        forest
    }

    /// Check that the edge `from_id → to_id` would close no cycle.
    ///
    /// Searches only what `to_id` reaches once the edge is in place, and
    /// reports the cycle through the new edge when the graph is acyclic
    /// without it.
    pub fn validate_add_dependency(
        &self,
        from_id: &T::Id,
        to_id: &T::Id,
    ) -> Result<(), GraphError<T::Id>> {
        let present = |id: &T::Id| {
            self.nodes
                .get(id)
                .map(|node| node.id())
                .ok_or_else(|| GraphError::NodeNotFound { id: id.clone() })
        };
        let (from, to) = (present(from_id)?, present(to_id)?);

        dependency_add_order(from, to, |id| self.present_dependencies(id)).map(drop)
    }

    /// The dependencies of `id` that are nodes of the graph, in declaration
    /// order.
    pub(crate) fn present_dependencies(&self, id: &T::Id) -> impl Iterator<Item = &'a T::Id> + '_ {
        self.nodes
            .get(id)
            .into_iter()
            .flat_map(|node| node.dependencies())
            .filter(|dependency| self.nodes.contains_key(*dependency))
    }

    /// Every node after all of its dependencies, seeded in the order the nodes
    /// were given to [`new`](Self::new), so the order and a reported cycle are
    /// a function of the input.
    fn topological_order(&self) -> Result<Vec<&'a T::Id>, GraphError<T::Id>> {
        cycle::topological_order(self.input_order.iter().copied(), |id| {
            self.present_dependencies(id)
        })
        .map_err(cycle_error)
    }

    /// Each node's rank, the length of its longest dependency path to a sink:
    /// 0 without dependencies in the graph, otherwise one more than its
    /// highest-ranked dependency. A cyclic graph has no ranks and yields
    /// [`GraphError::CycleDetected`].
    pub fn dependency_ranks(&self) -> Result<HashMap<&'a T::Id, u32>, GraphError<T::Id>> {
        let order = self.topological_order()?;
        let ranks = HashMap::with_capacity(order.len());
        Ok(order.into_iter().fold(ranks, |mut ranks, id| {
            let rank = self
                .present_dependencies(id)
                .map(|dependency| ranks[dependency] + 1)
                .max()
                .unwrap_or(0);
            ranks.insert(id, rank);
            ranks
        }))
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
        self.topological_order().map(|_| ())
    }

    /// Direct dependencies reachable by a path of at least two edges.
    fn redundant_dependencies(
        &self,
        node_id: &T::Id,
        ranks: &HashMap<&T::Id, u32>,
    ) -> HashSet<&'a T::Id> {
        let direct: HashSet<_> = self.present_dependencies(node_id).collect();
        let Some(min_rank) = direct.iter().filter_map(|id| ranks.get(*id)).min() else {
            return HashSet::new();
        };

        // Rank strictly decreases along each edge. At the lowest target rank
        // only a direct dependency can still contribute to the reduction.
        let walk = breadth_first_walk(
            direct.iter().flat_map(|id| self.present_dependencies(id)),
            0,
            |id| Ok::<_, Infallible>(self.present_dependencies(id)),
            |id| {
                ranks.get(*id).is_some_and(|rank| {
                    rank > min_rank || (rank == min_rank && direct.contains(*id))
                })
            },
        )
        .unwrap_or_else(|never| match never {});
        walk.reached
            .into_iter()
            .map(|(id, _)| id)
            .filter(|id| direct.contains(id))
            .collect()
    }

    /// Minimal in-graph dependencies in declaration order, using this graph's
    /// [dependency ranks](Self::dependency_ranks).
    pub fn compute_transitive_reduction(
        &self,
        node_id: &T::Id,
        ranks: &HashMap<&T::Id, u32>,
    ) -> Vec<&'a T> {
        let mut excluded = self.redundant_dependencies(node_id, ranks);
        self.present_dependencies(node_id)
            .filter(|id| excluded.insert(*id))
            .filter_map(|id| self.nodes.get(id).copied())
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

    /// Redundant edges in input node and dependency order, or the detector's cycle.
    pub fn find_redundant_edges(
        &self,
    ) -> Result<impl Iterator<Item = (&'a T, &'a T)> + '_, GraphError<T::Id>> {
        let ranks = self.dependency_ranks()?;
        Ok(self
            .input_order
            .iter()
            .filter_map(|id| self.nodes.get(*id).copied())
            .flat_map(move |node| {
                let redundant = self.redundant_dependencies(node.id(), &ranks);
                node.dependencies()
                    .filter(move |id| redundant.contains(*id))
                    .filter_map(move |id| self.nodes.get(id).map(|&dependency| (node, dependency)))
            }))
    }
}

/// The error for a closed path of borrowed ids.
fn cycle_error<Id: Clone>(path: Vec<&Id>) -> GraphError<Id> {
    GraphError::CycleDetected {
        path: path.into_iter().cloned().collect(),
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
        let mut pending = vec![(self, None)];
        let mut built = Vec::new();
        while let Some((occurrence, child_start)) = pending.pop() {
            if let Some(child_start) = child_start {
                let children = built.split_off(child_start);
                built.push(build(occurrence, children));
            } else {
                pending.push((occurrence, Some(built.len())));
                pending.extend(occurrence.children.iter().rev().map(|child| (child, None)));
            }
        }
        built.remove(0)
    }
}

impl<T> Drop for Expansion<'_, T> {
    fn drop(&mut self) {
        let mut pending = std::mem::take(&mut self.children);
        while let Some(mut occurrence) = pending.pop() {
            pending.append(&mut occurrence.children);
        }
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
        let ranks = graph.dependency_ranks().unwrap();

        assert_eq!(
            graph
                .compute_transitive_reduction(&"A".to_string(), &ranks)
                .iter()
                .map(|node| node.id().as_str())
                .collect::<Vec<_>>(),
            ["B"]
        );
        assert!(graph
            .compute_transitive_reduction(&"missing".to_string(), &ranks)
            .is_empty());
        assert!(graph
            .find_shortest_path(&"A".to_string(), &"missing".to_string())
            .is_empty());
        assert!(graph
            .find_shortest_path(&"missing".to_string(), &"A".to_string())
            .is_empty());
        assert!(graph.find_redundant_edges().unwrap().next().is_none());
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
            let ranks = graph.dependency_ranks().unwrap();
            let belongs_to_input = |node: &TestNode| refs.iter().any(|input| std::ptr::eq(*input, node));

            for node in &nodes {
                for dependency in graph.compute_transitive_reduction(node.id(), &ranks) {
                    proptest::prop_assert!(belongs_to_input(dependency));
                }
                for target in &nodes {
                    for step in graph.find_shortest_path(node.id(), target.id()) {
                        proptest::prop_assert!(belongs_to_input(step));
                    }
                }
            }
            for (from, to) in graph.find_redundant_edges().unwrap() {
                proptest::prop_assert!(belongs_to_input(from));
                proptest::prop_assert!(belongs_to_input(to));
            }
        }
    }

    #[cfg(test)]
    mod dependency_add_tests {
        use super::*;
        use proptest::prelude::*;
        use proptest::test_runner::TestRunner;

        fn effects<'a>(
            graph: &DependencyGraph<'a, TestNode>,
            source: &'a String,
            targets: &[&'a String],
        ) -> Vec<DependencyAddResult<String>> {
            dependency_add_effects(
                source,
                targets,
                |id| graph.present_dependencies(id),
                |id| graph.dependents_of(id).map(GraphNode::id),
            )
        }

        fn requests() -> impl Strategy<Value = (Vec<u32>, usize, u32)> {
            let arbitrary = (
                prop::collection::vec(any::<u32>(), 2..16),
                any::<usize>(),
                any::<u32>(),
            )
                .prop_map(|(masks, source, targets)| {
                    let source = 1 + source % (masks.len() - 1);
                    (masks, source, targets)
                });
            // Two targets share a sink, one reaches a third target, and a
            // grandparent of the source also points to shared and private sinks.
            let overlapping = (prop::collection::vec(any::<u32>(), 1..8), any::<bool>()).prop_map(
                |(mut masks, single)| {
                    let offset = masks.len();
                    let bit = |i: usize| 1u32 << (offset + i);
                    masks.extend([
                        0,
                        0,
                        bit(0),
                        bit(0) | bit(1),
                        0,
                        bit(4),
                        bit(5) | bit(0) | bit(1),
                    ]);
                    (
                        masks,
                        offset + 4,
                        if single {
                            bit(3)
                        } else {
                            bit(2) | bit(3) | bit(0)
                        },
                    )
                },
            );
            prop_oneof![arbitrary, overlapping]
        }

        /// Checks one request against whole-graph redundancy and shadow attribution.
        fn check_request(
            masks: &[u32],
            source: usize,
            requested: u32,
        ) -> Result<(), TestCaseError> {
            let nodes = dag_from_masks(masks);
            let original = DependencyGraph::new(&nodes.iter().collect::<Vec<_>>());
            let ranks = original.dependency_ranks().unwrap();
            let reduced: Vec<_> = nodes
                .iter()
                .map(|node| TestNode {
                    id: node.id.clone(),
                    deps: ids(&original.compute_transitive_reduction(&node.id, &ranks)),
                })
                .collect();
            let graph = DependencyGraph::new(&reduced.iter().collect::<Vec<_>>());
            let u = &reduced[source];
            let direct: HashSet<_> = u.dependencies().collect();
            let targets: Vec<_> = (0..source)
                .filter(|i| requested & (1 << i) != 0 && !direct.contains(&reduced[*i].id))
                .map(|i| &reduced[i].id)
                .collect();
            let mut final_nodes = reduced.clone();
            final_nodes[source]
                .deps
                .extend(targets.iter().copied().cloned());
            let final_graph = DependencyGraph::new(&final_nodes.iter().collect::<Vec<_>>());
            let redundant: HashSet<_> = final_graph
                .find_redundant_edges()
                .unwrap()
                .map(|(from, to)| (from.id.clone(), to.id.clone()))
                .collect();
            let effects: Vec<_> = effects(&graph, &u.id, &targets)
                .into_iter()
                .map(Result::unwrap)
                .collect();
            prop_assert_eq!(effects.len(), targets.len());
            // The published graph: added targets written, every shadowed edge dropped.
            let shadowed: HashSet<_> = effects
                .iter()
                .flat_map(|effect| effect.shadowed.iter().cloned())
                .collect();
            let mut published = reduced.clone();
            published[source].deps.extend(
                targets
                    .iter()
                    .zip(&effects)
                    .filter(|(_, effect)| effect.implied_by.is_none())
                    .map(|(target, _)| (*target).clone()),
            );
            for node in &mut published {
                node.deps
                    .retain(|to| !shadowed.contains(&(node.id.clone(), to.clone())));
            }
            let published_edge = |from: &String, to: &String| {
                published
                    .iter()
                    .any(|node| &node.id == from && node.deps.contains(to))
            };
            let published_graph = DependencyGraph::new(&published.iter().collect::<Vec<_>>());
            prop_assert_eq!(published_graph.find_redundant_edges().unwrap().count(), 0);
            let mut found = HashSet::new();
            for (target, effect) in targets.iter().zip(effects) {
                let requested_edge = (u.id.clone(), (*target).clone());
                prop_assert_eq!(
                    effect.implied_by.is_some(),
                    redundant.contains(&requested_edge)
                );
                if let Some(path) = &effect.implied_by {
                    prop_assert!(path.len() > 2);
                    prop_assert_eq!(path.first(), Some(&u.id));
                    prop_assert_eq!(path.last(), Some(*target));
                    prop_assert!(path
                        .windows(2)
                        .all(|step| published_edge(&step[0], &step[1])));
                    prop_assert!(effect.shadowed.is_empty());
                    found.insert(requested_edge);
                    continue;
                }
                let closure: HashSet<_> = graph
                    .get_transitive_dependencies(target)
                    .into_iter()
                    .map(|node| &node.id)
                    .chain([*target])
                    .collect();
                let expected: HashSet<_> = redundant
                    .iter()
                    .filter(|(from, to)| {
                        (from != &u.id || direct.contains(to)) && closure.contains(to)
                    })
                    .cloned()
                    .collect();
                let shadows: HashSet<_> = effect.shadowed.into_iter().collect();
                prop_assert_eq!(&shadows, &expected);
                found.extend(shadows);
            }
            prop_assert_eq!(found, redundant);
            Ok(())
        }

        /// Counterexamples to an implementation that ignores the source's
        /// descendants, as `(masks, source, requested)` over two reduced graphs:
        /// `u -> a -> b -> v` beside `p -> c -> d -> q` makes `u -> v` redundant;
        /// `u -> a -> d -> q` beside `p -> c -> b -> v` leaves it valid.
        const SINK_PATH_CASES: [([u32; 8], usize, u32); 2] = [
            ([0, 1, 2, 0, 8, 16, 32, 4], 7, 1),
            ([0, 1, 2, 4, 0, 16, 32, 64], 7, 1),
        ];

        /// Given `b -> c -> d`, the batch `s -> c, b, d` writes only `s -> b`, so
        /// each implying path runs through `s -> b`, never a skipped request.
        #[test]
        fn test_dependency_add_effects_paths_use_only_published_edges() {
            let [s, b, c, d] = ["s", "b", "c", "d"].map(String::from);
            let node = |id: &String, deps: &[&String]| TestNode {
                id: id.clone(),
                deps: deps.iter().map(|dep| (*dep).clone()).collect(),
            };
            let nodes = [
                node(&s, &[]),
                node(&b, &[&c]),
                node(&c, &[&d]),
                node(&d, &[]),
            ];
            let graph = DependencyGraph::new(&nodes.iter().collect::<Vec<_>>());

            let paths: Vec<_> = effects(&graph, &s, &[&c, &b, &d])
                .into_iter()
                .map(|effect| effect.unwrap().implied_by)
                .collect();

            assert_eq!(
                paths,
                [
                    Some(vec![s.clone(), b.clone(), c.clone()]),
                    None,
                    Some(vec![s, b, c, d]),
                ]
            );
        }

        #[test]
        fn test_dependency_add_matches_whole_graph_redundancy_and_exact_shadow_attribution() {
            SINK_PATH_CASES
                .iter()
                .try_for_each(|(masks, source, requested)| {
                    check_request(masks, *source, *requested)
                })
                .unwrap();
            TestRunner::default()
                .run(&requests(), |(masks, source, requested)| {
                    check_request(&masks, source, requested)
                })
                .unwrap();
        }
    }

    #[cfg(test)]
    mod reduction_tests {
        use super::*;
        use proptest::prelude::*;

        fn reduction_dags() -> impl Strategy<Value = Vec<TestNode>> {
            let with_shortcut = (prop::collection::vec(any::<u32>(), 5..16), any::<usize>())
                .prop_map(|(mut masks, shortcut)| {
                    // A chain with random chords, two equal-rank branches at its head,
                    // and a common parent with a shortcut into the lower half.
                    for (i, mask) in masks.iter_mut().enumerate().skip(1) {
                        *mask |= 1 << (i - 1);
                    }
                    let head = masks.len();
                    let branch = 1 << (head - 1);
                    masks.extend([branch, branch, (3 << head) | (1 << (shortcut % (head / 2)))]);
                    masks
                });
            prop_oneof![prop::collection::vec(any::<u32>(), 0..16), with_shortcut]
                .prop_map(|masks| dag_from_masks(&masks))
        }

        fn reachability(
            graph: &DependencyGraph<'_, TestNode>,
            nodes: &[TestNode],
        ) -> HashMap<String, HashSet<String>> {
            nodes
                .iter()
                .map(|node| {
                    let reached = graph
                        .get_transitive_dependencies(node.id())
                        .into_iter()
                        .map(|dep| dep.id.clone())
                        .collect();
                    (node.id.clone(), reached)
                })
                .collect()
        }

        fn pairwise_reduction(
            node: &TestNode,
            reachable: &HashMap<String, HashSet<String>>,
        ) -> Vec<String> {
            node.deps
                .iter()
                .filter(|dep| {
                    !node
                        .deps
                        .iter()
                        .any(|other| other != *dep && reachable[other].contains(*dep))
                })
                .cloned()
                .collect()
        }

        proptest! {
            #[test]
            fn test_transitive_reduction_preserves_reachability_and_matches_the_minimal_pairwise_reduction(nodes in reduction_dags()) {
                let graph = DependencyGraph::new(&nodes.iter().collect::<Vec<_>>());
                let ranks = graph.dependency_ranks().unwrap();
                let reachable = reachability(&graph, &nodes);
                let reduced: Vec<_> = nodes.iter().map(|node| TestNode {
                    id: node.id.clone(),
                    deps: ids(&graph.compute_transitive_reduction(node.id(), &ranks)),
                }).collect();
                let reduced_graph = DependencyGraph::new(&reduced.iter().collect::<Vec<_>>());
                let still_reachable = reachability(&reduced_graph, &reduced);
                prop_assert_eq!(&reachable, &still_reachable);
                for (before, after) in nodes.iter().zip(&reduced) {
                    prop_assert_eq!(&after.deps, &pairwise_reduction(before, &reachable));
                    prop_assert_eq!(&after.deps, &pairwise_reduction(after, &still_reachable));
                }
            }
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

#[cfg(test)]
mod expansion_tests {
    use super::*;

    struct ChainNode(usize, Vec<usize>);

    impl GraphNode for ChainNode {
        type Id = usize;

        fn id(&self) -> &usize {
            &self.0
        }

        fn dependencies(&self) -> impl Iterator<Item = &usize> {
            self.1.iter()
        }
    }

    #[test]
    fn test_expansion_fold_counts_a_deep_chain_on_a_small_stack() {
        std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(|| {
                let count = 100_000;
                let nodes: Vec<_> = (0..count)
                    .map(|id| {
                        ChainNode(id, (id + 1 < count).then_some(id + 1).into_iter().collect())
                    })
                    .collect();
                let refs: Vec<_> = nodes.iter().collect();
                let graph = DependencyGraph::new(&refs);
                let forest = graph.expand(&0, Direction::Dependencies, 0);
                assert_eq!(
                    forest[0]
                        .fold(&|_, children: Vec<usize>| 1 + children.into_iter().sum::<usize>()),
                    count - 1
                );
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
