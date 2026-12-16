use std::collections::{BTreeMap, BTreeSet};

pub fn topo_sort(edges: &[(&str, &str)]) -> Result<Vec<String>, String> {
    let mut indegree: BTreeMap<&str, usize> = BTreeMap::new();
    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for &(from, to) in edges {
        indegree.entry(from).or_insert(0);
        *indegree.entry(to).or_insert(0) += 1;
        adj.entry(from).or_default().push(to);
    }

    let mut ready: BTreeSet<&str> = indegree
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(n, _)| *n)
        .collect();

    let mut order = Vec::new();
    while let Some(node) = ready.pop_first() {
        order.push(node.to_string());
        if let Some(next_nodes) = adj.get(node) {
            for &next in next_nodes {
                let d = indegree.get_mut(next).unwrap();
                *d -= 1;
                if *d == 0 {
                    ready.insert(next);
                }
            }
        }
    }

    if order.len() != indegree.len() {
        return Err("cycle detected".to_string());
    }
    Ok(order)
}
