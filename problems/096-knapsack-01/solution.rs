pub fn knapsack(items: &[(usize, u64)], capacity: usize) -> u64 {
    let mut dp = vec![0u64; capacity + 1];
    for &(w, v) in items {
        if w > capacity {
            continue;
        }
        for c in (w..=capacity).rev() {
            dp[c] = dp[c].max(dp[c - w] + v);
        }
    }
    dp[capacity]
}
