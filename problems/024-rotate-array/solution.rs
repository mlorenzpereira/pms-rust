pub fn rotate<const N: usize>(arr: [i32; N], k: usize) -> [i32; N] {
    let mut out = arr;
    if N > 0 {
        out.rotate_left(k % N);
    }
    out
}
