//! Acyclicity and ordering over symbolic keyed graphs.
//!
//! [`DependencyGraph`](super::DependencyGraph) needs nodes that carry a real id.
//! Callers that reason about a graph before it exists — batch creation over
//! symbolic keys, breakdown over child indices, template roles, profile-package
//! ids — hold nothing but an adjacency list. [`find_keyed_cycle`] and
//! [`keyed_topological_order`] run the one detector over any `(K, Vec<K>)`
//! adjacency.

use std::collections::HashMap;
use std::hash::Hash;

/// Find one cycle in a keyed adjacency list, or `None` when it is acyclic:
/// the cycle [`keyed_topological_order`] refuses with.
pub fn find_keyed_cycle<K: Eq + Hash + Clone>(adjacency: &[(K, Vec<K>)]) -> Option<Vec<K>> {
    keyed_topological_order(adjacency).err()
}

/// Order the keys of a keyed adjacency list so each key follows every key it
/// points at, or report the cycle that makes such an order impossible
/// (`@/inv/dag-acyclic`).
///
/// `adjacency` pairs each key with the keys it points at. An edge to a key
/// absent from `adjacency` is ignored, so an unresolved reference stays an
/// unresolved reference, and a key that repeats takes its edges from its last
/// entry. The order holds each key once.
///
/// Keys are searched in `adjacency` order by
/// [`topological_order`](super::cycle::topological_order), whose closed-path
/// cycle `Err` carries.
pub fn keyed_topological_order<K: Eq + Hash + Clone>(
    adjacency: &[(K, Vec<K>)],
) -> Result<Vec<K>, Vec<K>> {
    let edges: HashMap<&K, &[K]> = adjacency.iter().map(|(k, ks)| (k, ks.as_slice())).collect();
    let owned = |keys: Vec<&K>| keys.into_iter().cloned().collect();

    super::cycle::topological_order(adjacency.iter().map(|(key, _)| key), |key| {
        edges
            .get(key)
            .into_iter()
            .flat_map(|targets| targets.iter())
            .filter(|target| edges.contains_key(target))
    })
    .map(owned)
    .map_err(owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adjacency<'k>(pairs: &[(&'k str, &[&'k str])]) -> Vec<(&'k str, Vec<&'k str>)> {
        pairs
            .iter()
            .map(|(key, targets)| (*key, targets.to_vec()))
            .collect()
    }

    #[test]
    fn test_keyed_topological_order_ignores_edges_to_unknown_keys() {
        let graph = adjacency(&[
            ("a", &["missing", "b"]),
            ("b", &["gone", "b2"]),
            ("b2", &[]),
        ]);

        assert_eq!(keyed_topological_order(&graph), Ok(vec!["b2", "b", "a"]));
    }

    #[test]
    fn test_keyed_topological_order_takes_a_repeated_keys_last_edges() {
        // The repeated key is ordered once, under its last entry's edges, which
        // here drop the edge that would close a cycle.
        let graph = adjacency(&[("a", &["b"]), ("b", &["a"]), ("b", &[])]);

        assert_eq!(keyed_topological_order(&graph), Ok(vec!["b", "a"]));
    }
}
