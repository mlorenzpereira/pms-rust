pub fn unique_sorted(mut v: Vec<i32>) -> Vec<i32> {
    v.sort();
    v.dedup();
    v
}

pub fn remove_negatives(v: &mut Vec<i32>) {
    v.retain(|&x| x >= 0);
}
