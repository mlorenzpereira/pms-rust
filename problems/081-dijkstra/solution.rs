use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn dijkstra(graph: &[Vec<(usize, u32)>], start: usize) -> Vec<Option<u32>> {
    let mut dist: Vec<Option<u32>> = vec![None; graph.len()];
    if start >= graph.len() {
        return dist;
    }

    let mut heap = BinaryHeap::new();
    dist[start] = Some(0);
    heap.push(Reverse((0u32, start)));

    while let Some(Reverse((d, node))) = heap.pop() {
        if dist[node].is_some_and(|best| d > best) {
            continue; // stale entry: a shorter path was already processed
        }
        for &(next, weight) in &graph[node] {
            let candidate = d.saturating_add(weight);
            let improved = match dist[next] {
                None => true,
                Some(cur) => candidate < cur,
            };
            if improved {
                dist[next] = Some(candidate);
                heap.push(Reverse((candidate, next)));
            }
        }
    }
    dist
}
