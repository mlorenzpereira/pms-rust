pub fn swap<A, B>(pair: (A, B)) -> (B, A) {
    let (a, b) = pair;
    (b, a)
}

pub fn min_max(nums: &[i32]) -> Option<(i32, i32)> {
    let first = *nums.first()?;
    Some(nums.iter().fold((first, first), |(lo, hi), &x| (lo.min(x), hi.max(x))))
}
