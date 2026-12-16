pub fn dot(a: &[i64], b: &[i64]) -> i64 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

pub fn pairwise_diffs(nums: &[i32]) -> Vec<i32> {
    nums.windows(2).map(|w| w[1] - w[0]).collect()
}

pub fn chunk_sums(nums: &[i32], size: usize) -> Vec<i32> {
    if size == 0 {
        return Vec::new();
    }
    nums.chunks(size).map(|c| c.iter().sum()).collect()
}

pub fn weighted_sum(nums: &[i32]) -> i64 {
    nums.iter()
        .enumerate()
        .fold(0i64, |acc, (i, &v)| acc + (i as i64 + 1) * v as i64)
}
