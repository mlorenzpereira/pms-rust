use std::collections::HashMap;

pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut seen: HashMap<i32, usize> = HashMap::new();
    for (j, &n) in nums.iter().enumerate() {
        if let Some(&i) = seen.get(&(target - n)) {
            return Some((i, j));
        }
        seen.entry(n).or_insert(j);
    }
    None
}
