pub fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

pub fn call_times<F>(mut f: F, k: usize) -> Vec<u32>
where
    F: FnMut() -> u32,
{
    let mut out = Vec::with_capacity(k);
    for _ in 0..k {
        out.push(f());
    }
    out
}
