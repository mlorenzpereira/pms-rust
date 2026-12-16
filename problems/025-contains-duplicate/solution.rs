use std::collections::HashSet;

pub fn has_duplicate(nums: &[i32]) -> bool {
    let mut seen = HashSet::new();
    for &n in nums {
        if !seen.insert(n) {
            return true;
        }
    }
    false
}
