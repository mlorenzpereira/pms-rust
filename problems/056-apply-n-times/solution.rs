pub fn apply_n<T, F>(f: F, n: usize, x: T) -> T
where
    F: Fn(T) -> T,
{
    let mut acc = x;
    for _ in 0..n {
        acc = f(acc);
    }
    acc
}
