pub fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

pub fn lcm(a: u64, b: u64) -> Option<u64> {
    if a == 0 || b == 0 {
        return Some(0);
    }
    (a / gcd(a, b)).checked_mul(b)
}

pub fn gcd_of(nums: &[u64]) -> Option<u64> {
    let (first, rest) = nums.split_first()?;
    Some(rest.iter().fold(*first, |acc, &n| gcd(acc, n)))
}
