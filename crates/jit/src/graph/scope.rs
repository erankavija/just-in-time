//! Bounded views of the issue graph: the node set one scoped read returns.
//!
//! Every scope is closed under resolved ancestry, so each returned node's
//! `parent` is returned too and a reader never needs the rest of the graph to
//! place it. Visits start from the scope's seeds, so a scope costs what it
//! selects, except [`GraphScope::Open`], which scans the input because no index
//! maps a state to its issues; a caller that keeps a resolution keeps that
//! selection with it.

use std::borrow::Borrow;
use std::collections::BTreeSet;

use super::hierarchy::{HierarchyNode, HierarchyResolution};
use super::GraphNode;

/// Which part of the graph a read returns.
#[derive(Debug, Clone, Copy)]
pub enum GraphScope<'s, Id> {
    /// Open nodes.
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
pub fn scope_ids<T: HierarchyNode, S: Borrow<T>>(
    resolution: &HierarchyResolution<T, S>,
    scope: GraphScope<'_, T::Id>,
    is_open: impl Fn(&T) -> bool,
) -> BTreeSet<T::Id> {
    let seeds: Vec<T::Id> = match scope {
        GraphScope::Open => resolution
            .input_nodes()
            .filter(|node| is_open(node))
            .map(|node| node.id().clone())
            .collect(),
        GraphScope::Around(id) => resolution.node(id).map_or_else(Vec::new, |node| {
            std::iter::once(node.id())
                .chain(node.dependencies())
                .chain(resolution.dependents(id).map(GraphNode::id))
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

    #[derive(Clone)]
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
        resolution: &HierarchyResolution<T, &T>,
        id: &str,
    ) -> BTreeSet<String> {
        std::iter::successors(Some(id.to_string()), |current| {
            resolution.parent(current).cloned()
        })
        .collect()
    }

    /// The expected selection: the seeds and their ancestors.
    fn closed<'s>(
        resolution: &HierarchyResolution<Node, &Node>,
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

            let open_seeds = nodes.iter().filter(|n| n.open).map(|n| &n.id);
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

    proptest! {
        /// A resolution that owns its nodes, rebuilt from another's facts,
        /// selects what the borrowing one selects for every scope.
        #[test]
        fn prop_scope_ids_of_an_owned_resolution_match_the_borrowing_one(
            spec in arbitrary_dag(),
            open in prop::collection::vec(any::<bool>(), 1..8),
        ) {
            let config = crate::test_taxonomy::test_taxonomy().hierarchy_config();
            let nodes = build(&spec, &open);
            let refs: Vec<&Node> = nodes.iter().collect();
            let borrowed = resolve_hierarchy(&refs, &config).unwrap();
            let facts = borrowed.iter().map(|(id, facts)| (id.clone(), facts.clone())).collect();
            let owned = HierarchyResolution::<Node>::from_resolved(nodes.clone(), facts);
            let named: Vec<String> = nodes.iter().step_by(2).map(|n| n.id.clone()).collect();
            prop_assert_eq!(
                scope_ids(&owned, GraphScope::Open, |n| n.open),
                scope_ids(&borrowed, GraphScope::Open, |n| n.open)
            );
            prop_assert_eq!(
                scope_ids(&owned, GraphScope::Named(&named), |n| n.open),
                scope_ids(&borrowed, GraphScope::Named(&named), |n| n.open)
            );
            for node in &nodes {
                for scope in [GraphScope::Around(&node.id), GraphScope::Under(&node.id)] {
                    prop_assert_eq!(
                        scope_ids(&owned, scope.clone(), |n| n.open),
                        scope_ids(&borrowed, scope, |n| n.open)
                    );
                }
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
