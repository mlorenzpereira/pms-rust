pub fn make_counter() -> impl FnMut() -> u32 {
    || -> u32 { todo!() }
}

pub fn call_times<F>(mut f: F, k: usize) -> Vec<u32>
where
    F: FnMut() -> u32,
{
    todo!()
}
