//! Bounded views of the issue graph: the node set one scoped read returns.
//!
//! Every scope is closed under resolved ancestry, so each returned node's
//! `parent` is returned too and a reader never needs the rest of the graph to
//! place it. Visits start from the scope's seeds; [`GraphScope::Open`] and the
//! dependents of [`GraphScope::Around`] scan the input, because no index maps a
//! state or a dependency target to its issues.

use std::collections::BTreeSet;

use super::hierarchy::{HierarchyNode, HierarchyResolution};
use super::GraphNode;

/// Which part of the graph a read returns.
#[derive(Debug, Clone, Copy)]
pub enum GraphScope<'s, Id> {
    /// Open nodes and the nodes they depend on.
    Open,
    /// One node, its dependencies, and its dependents.
    Around(&'s Id),
    /// One node and its containment subtree.
    Under(&'s Id),
    /// The named nodes.
    Named(&'s [Id]),
}

/// The ids `scope` selects from `resolution`'s input, with every selected
/// node's ancestors. A seed id absent from the input selects nothing.
pub fn scope_ids<T: HierarchyNode>(
    resolution: &HierarchyResolution<'_, T>,
    scope: GraphScope<'_, T::Id>,
    is_open: impl Fn(&T) -> bool,
) -> BTreeSet<T::Id> {
    let seeds: Vec<T::Id> = match scope {
        GraphScope::Open => resolution
            .input_nodes()
            .filter(|node| is_open(node))
            .flat_map(|node| std::iter::once(node.id()).chain(node.dependencies()))
            .cloned()
            .collect(),
        GraphScope::Around(id) => resolution.node(id).map_or_else(Vec::new, |node| {
            std::iter::once(node.id())
                .chain(node.dependencies())
                .chain(
                    resolution
                        .input_nodes()
                        .filter(|other| other.dependencies().any(|dep| dep == id))
                        .map(GraphNode::id),
                )
                .cloned()
                .collect()
        }),
        GraphScope::Under(id) => resolution
            .membership_closure(id)
            .into_iter()
            .map(|node| node.id().clone())
            .collect(),
        GraphScope::Named(ids) => ids.to_vec(),
    };
    seeds
        .into_iter()
        .filter(|id| resolution.node(id).is_some())
        .fold(BTreeSet::new(), |mut selected, id| {
            let mut next = Some(id);
            while let Some(current) = next.take() {
                next = resolution.parent(&current).cloned();
                if !selected.insert(current) {
                    break;
                }
            }
            selected
        })
}

#[cfg(test)]
mod proptests {
    use super::*;
    use crate::graph::hierarchy::resolve_hierarchy;
    use crate::test_harness::arbitrary_dag;
    use proptest::prelude::*;

    struct Node {
        id: String,
        deps: Vec<String>,
        type_name: Option<String>,
        open: bool,
    }

    impl GraphNode for Node {
        type Id = String;

        fn id(&self) -> &String {
            &self.id
        }
        fn dependencies(&self) -> impl Iterator<Item = &String> + '_ {
            self.deps.iter()
        }
    }

    impl HierarchyNode for Node {
        fn type_name(&self) -> Option<&str> {
            self.type_name.as_deref()
        }
    }

    fn build(spec: &[(Option<u8>, Vec<usize>)], open: &[bool]) -> Vec<Node> {
        spec.iter()
            .enumerate()
            .map(|(k, (ty, deps))| Node {
                id: format!("n{k}"),
                deps: deps.iter().map(|i| format!("n{i}")).collect(),
                type_name: ty.map(|level| {
                    crate::test_taxonomy::test_taxonomy()
                        .type_at_level(level)
                        .to_string()
                }),
                open: open[k % open.len()],
            })
            .collect()
    }

    /// `id` and its resolved ancestors.
    fn with_ancestors<T: HierarchyNode<Id = String>>(
        resolution: &HierarchyResolution<'_, T>,
        id: &str,
    ) -> BTreeSet<String> {
        std::iter::successors(Some(id.to_string()), |current| {
            resolution.parent(current).cloned()
        })
        .collect()
    }

    /// The expected selection: the seeds and their ancestors.
    fn closed<'s>(
        resolution: &HierarchyResolution<'_, Node>,
        seeds: impl IntoIterator<Item = &'s String>,
    ) -> BTreeSet<String> {
        seeds
            .into_iter()
            .flat_map(|id| with_ancestors(resolution, id))
            .collect()
    }

    proptest! {
        /// Each scope selects exactly its seeds and their ancestors.
        #[test]
        fn prop_scope_ids_select_the_seeds_and_their_ancestors(
            spec in arbitrary_dag(),
            open in prop::collection::vec(any::<bool>(), 1..8),
        ) {
            let config = crate::test_taxonomy::test_taxonomy().hierarchy_config();
            let nodes = build(&spec, &open);
            let refs: Vec<&Node> = nodes.iter().collect();
            let resolution = resolve_hierarchy(&refs, &config).unwrap();

            let open_seeds = nodes
                .iter()
                .filter(|n| n.open)
                .flat_map(|n| std::iter::once(&n.id).chain(&n.deps));
            prop_assert_eq!(
                scope_ids(&resolution, GraphScope::Open, |n| n.open),
                closed(&resolution, open_seeds)
            );

            for node in &nodes {
                let around = std::iter::once(&node.id)
                    .chain(&node.deps)
                    .chain(nodes.iter().filter(|o| o.deps.contains(&node.id)).map(|o| &o.id));
                prop_assert_eq!(
                    scope_ids(&resolution, GraphScope::Around(&node.id), |n| n.open),
                    closed(&resolution, around)
                );

                let subtree: Vec<String> = resolution
                    .membership_closure(&node.id)
                    .iter()
                    .map(|n| n.id.clone())
                    .collect();
                prop_assert_eq!(
                    scope_ids(&resolution, GraphScope::Under(&node.id), |n| n.open),
                    closed(&resolution, &subtree)
                );
            }
        }
    }

    #[test]
    fn test_scope_ids_select_nothing_for_an_absent_seed() {
        let config = crate::test_taxonomy::test_taxonomy().hierarchy_config();
        let nodes = build(&[(None, vec![])], &[true]);
        let refs: Vec<&Node> = nodes.iter().collect();
        let resolution = resolve_hierarchy(&refs, &config).unwrap();
        let absent = "missing".to_string();

        for scope in [
            GraphScope::Around(&absent),
            GraphScope::Under(&absent),
            GraphScope::Named(std::slice::from_ref(&absent)),
        ] {
            assert!(scope_ids(&resolution, scope, |n| n.open).is_empty());
        }
    }
}
