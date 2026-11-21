//! The cycle detector every acyclicity check derives from (`@/inv/dag-acyclic`).

use std::collections::HashMap;
use std::hash::Hash;

/// Depth-first colouring: a node on the active path, or one whose neighbours
/// are exhausted.
#[derive(Clone, Copy)]
enum Mark {
    Visiting,
    Done,
}

/// Order every node reachable from `seeds` so that each follows all of its
/// neighbours, or return the first cycle the search closes.
///
/// `neighbours` yields the nodes a node points at; every node it yields is
/// searched. Seeds and neighbours are visited in the order given, which makes
/// the result a function of the input. The work is linear in the nodes and
/// edges reachable from `seeds`, on an explicit stack.
///
/// A cycle is a closed path: consecutive nodes are edges and the first node
/// repeats as the last, so a self-loop reads `[a, a]`.
pub fn topological_order<N, I>(
    seeds: impl IntoIterator<Item = N>,
    mut neighbours: impl FnMut(N) -> I,
) -> Result<Vec<N>, Vec<N>>
where
    N: Copy + Eq + Hash,
    I: IntoIterator<Item = N>,
{
    let mut marks: HashMap<N, Mark> = HashMap::new();
    let mut order = Vec::new();
    // One frame per node of the active path, with its unexplored neighbours.
    let mut stack: Vec<(N, I::IntoIter)> = Vec::new();

    for seed in seeds {
        if marks.contains_key(&seed) {
            continue;
        }
        marks.insert(seed, Mark::Visiting);
        stack.push((seed, neighbours(seed).into_iter()));

        while let Some((node, pending)) = stack.last_mut() {
            let Some(next) = pending.next() else {
                marks.insert(*node, Mark::Done);
                order.push(*node);
                stack.pop();
                continue;
            };
            match marks.get(&next) {
                Some(Mark::Done) => {}
                Some(Mark::Visiting) => {
                    let entry = stack
                        .iter()
                        .position(|(active, _)| *active == next)
                        .unwrap_or(0);
                    return Err(stack[entry..]
                        .iter()
                        .map(|(active, _)| *active)
                        .chain(std::iter::once(next))
                        .collect());
                }
                None => {
                    marks.insert(next, Mark::Visiting);
                    stack.push((next, neighbours(next).into_iter()));
                }
            }
        }
    }

    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::topological_order;
    use crate::graph::{
        find_keyed_cycle, keyed_topological_order, DependencyGraph, GraphError, GraphNode,
    };
    use std::collections::{HashMap, HashSet};

    struct Node {
        id: u32,
        deps: Vec<u32>,
    }

    impl GraphNode for Node {
        type Id = u32;

        fn id(&self) -> &u32 {
            &self.id
        }

        fn dependencies(&self) -> impl Iterator<Item = &u32> + '_ {
            self.deps.iter()
        }
    }

    const CHAIN: u32 = 100_000;

    /// `0 → 1 → … → CHAIN - 1`, the last node pointing at `closing` when given.
    fn chain(closing: Option<u32>) -> Vec<Node> {
        (0..CHAIN)
            .map(|id| Node {
                id,
                deps: (id + 1 < CHAIN)
                    .then_some(id + 1)
                    .or(closing)
                    .into_iter()
                    .collect(),
            })
            .collect()
    }

    /// The closed path the chain forms once its last node points back at 0.
    fn closed_chain_path() -> Vec<u32> {
        (0..CHAIN).chain([0]).collect()
    }

    /// Run `check` on a thread whose stack a per-node recursion would overflow.
    fn on_small_stack(check: impl FnOnce() + Send + 'static) {
        std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(check)
            .expect("the thread starts")
            .join()
            .expect("the check passes without overflowing the stack");
    }

    #[test]
    fn test_topological_order_orders_a_100k_chain_on_a_small_stack() {
        on_small_stack(|| {
            let order = topological_order([0], |id| (id + 1 < CHAIN).then_some(id + 1));

            assert_eq!(order, Ok((0..CHAIN).rev().collect()));
        });
    }

    #[test]
    fn test_topological_order_reports_a_100k_cycle_on_a_small_stack() {
        on_small_stack(|| {
            let cycle = topological_order([0], |id| [(id + 1) % CHAIN]);

            assert_eq!(cycle, Err(closed_chain_path()));
        });
    }

    #[test]
    fn test_validate_dag_accepts_a_100k_chain_on_a_small_stack() {
        on_small_stack(|| {
            let nodes = chain(None);
            let refs: Vec<&Node> = nodes.iter().collect();

            assert_eq!(DependencyGraph::new(&refs).validate_dag(), Ok(()));
        });
    }

    #[test]
    fn test_validate_dag_names_a_100k_cycle_on_a_small_stack() {
        on_small_stack(|| {
            let nodes = chain(Some(0));
            let refs: Vec<&Node> = nodes.iter().collect();

            assert_eq!(
                DependencyGraph::new(&refs).validate_dag(),
                Err(GraphError::CycleDetected {
                    path: closed_chain_path()
                })
            );
        });
    }

    #[test]
    fn test_dependency_ranks_ranks_a_100k_chain_on_a_small_stack() {
        on_small_stack(|| {
            let nodes = chain(None);
            let refs: Vec<&Node> = nodes.iter().collect();

            let ranks = DependencyGraph::new(&refs)
                .dependency_ranks()
                .expect("a chain is acyclic");

            assert_eq!(ranks.len(), nodes.len());
            assert!(nodes
                .iter()
                .all(|node| ranks[&node.id] == CHAIN - 1 - node.id));
        });
    }

    #[test]
    fn test_validate_add_dependency_names_the_cycle_the_edge_closes() {
        // 0 → 1 → 2, and 3 → 4 → 3 out of reach of every edge target below.
        let nodes: Vec<Node> = [
            (0, vec![1]),
            (1, vec![2]),
            (2, vec![]),
            (3, vec![4]),
            (4, vec![3]),
        ]
        .into_iter()
        .map(|(id, deps)| Node { id, deps })
        .collect();
        let refs: Vec<&Node> = nodes.iter().collect();
        let graph = DependencyGraph::new(&refs);

        assert_eq!(
            graph.validate_add_dependency(&2, &0),
            Err(GraphError::CycleDetected {
                path: vec![0, 1, 2, 0]
            })
        );
        assert_eq!(
            graph.validate_add_dependency(&1, &1),
            Err(GraphError::CycleDetected { path: vec![1, 1] })
        );
        // Only the subgraph the target reaches is searched.
        assert_eq!(graph.validate_add_dependency(&0, &2), Ok(()));
    }

    #[test]
    fn test_find_keyed_cycle_reports_the_cycle_the_keyed_order_refuses_with() {
        // `a` reaches the cycle b → c → b without being on it.
        let cyclic = [("a", vec!["b"]), ("b", vec!["c"]), ("c", vec!["b"])];
        let acyclic = [("a", vec!["b"]), ("b", vec![])];

        assert_eq!(keyed_topological_order(&cyclic), Err(vec!["b", "c", "b"]));
        assert_eq!(find_keyed_cycle(&cyclic), Some(vec!["b", "c", "b"]));
        assert_eq!(find_keyed_cycle(&acyclic), None);
    }

    #[test]
    fn test_graph_error_displays_the_cycle_as_an_arrow_path() {
        let error = GraphError::CycleDetected {
            path: vec!["a", "b", "a"],
        };

        assert_eq!(error.to_string(), "Dependency cycle: a → b → a");
    }

    /// Nodes `0..masks.len()`, bit `j` of `masks[i]` being the edge `i → j`, so
    /// the generated graphs include self-loops and cycles.
    fn edges_from_masks(masks: &[u32]) -> Vec<Vec<usize>> {
        masks
            .iter()
            .map(|mask| {
                (0..masks.len())
                    .filter(|target| mask & (1 << target) != 0)
                    .collect()
            })
            .collect()
    }

    /// Reference closure: the nodes `from` reaches by at least one edge.
    fn reached_from(edges: &[Vec<usize>], from: usize) -> HashSet<usize> {
        let mut reached = HashSet::new();
        let mut frontier = edges[from].clone();
        while let Some(node) = frontier.pop() {
            if reached.insert(node) {
                frontier.extend(&edges[node]);
            }
        }
        reached
    }

    proptest::proptest! {
        /// From any seed set over any graph, the detector reports a cycle
        /// exactly when a seed reaches a node that reaches itself; the path it
        /// reports is a cycle of the graph; and an order holds each reached
        /// node once, after every node it points at.
        #[test]
        fn prop_topological_order_orders_or_reports_a_real_cycle(
            masks in proptest::collection::vec(0u32..128, 1..8),
            seed_mask in 0u32..128,
        ) {
            let edges = edges_from_masks(&masks);
            let seeds: Vec<usize> = (0..edges.len())
                .filter(|node| seed_mask & (1 << node) != 0)
                .collect();
            let searched: HashSet<usize> = seeds
                .iter()
                .flat_map(|seed| reached_from(&edges, *seed).into_iter().chain([*seed]))
                .collect();
            let reaches_a_cycle = searched
                .iter()
                .any(|node| reached_from(&edges, *node).contains(node));

            match topological_order(seeds, |node| edges[node].iter().copied()) {
                Err(path) => {
                    proptest::prop_assert!(reaches_a_cycle);
                    proptest::prop_assert!(path.len() >= 2);
                    proptest::prop_assert_eq!(path.first(), path.last());
                    proptest::prop_assert!(path.windows(2).all(|edge| edges[edge[0]].contains(&edge[1])));
                    proptest::prop_assert!(path.iter().all(|node| searched.contains(node)));
                }
                Ok(order) => {
                    proptest::prop_assert!(!reaches_a_cycle);
                    let position: HashMap<usize, usize> = order
                        .iter()
                        .enumerate()
                        .map(|(position, node)| (*node, position))
                        .collect();
                    proptest::prop_assert_eq!(position.len(), order.len());
                    proptest::prop_assert_eq!(
                        position.keys().copied().collect::<HashSet<_>>(),
                        searched
                    );
                    proptest::prop_assert!(order.iter().all(|node| edges[*node]
                        .iter()
                        .all(|target| position[target] < position[node])));
                }
            }
        }

        /// On any graph, ranks exist exactly when the graph is acyclic, a rank
        /// is 0 without dependencies in the graph and otherwise one more than
        /// the highest dependency rank, and a cyclic graph yields the error
        /// `validate_dag` reports.
        #[test]
        fn prop_dependency_ranks_follow_the_longest_path_definition(
            masks in proptest::collection::vec(0u32..256, 1..8),
        ) {
            // Bit `masks.len()` is an edge to a node the graph does not hold.
            let nodes: Vec<Node> = masks
                .iter()
                .enumerate()
                .map(|(id, mask)| Node {
                    id: id as u32,
                    deps: (0..=masks.len() as u32).filter(|dep| mask & (1 << dep) != 0).collect(),
                })
                .collect();
            let refs: Vec<&Node> = nodes.iter().collect();
            let graph = DependencyGraph::new(&refs);

            match graph.dependency_ranks() {
                Err(error) => proptest::prop_assert_eq!(Err(error), graph.validate_dag()),
                Ok(ranks) => {
                    proptest::prop_assert_eq!(graph.validate_dag(), Ok(()));
                    proptest::prop_assert_eq!(ranks.len(), nodes.len());
                    for node in &nodes {
                        let expected = node
                            .deps
                            .iter()
                            .filter_map(|dep| ranks.get(dep))
                            .map(|rank| rank + 1)
                            .max()
                            .unwrap_or(0);
                        proptest::prop_assert_eq!(ranks[&node.id], expected);
                    }
                }
            }
        }
    }
}
