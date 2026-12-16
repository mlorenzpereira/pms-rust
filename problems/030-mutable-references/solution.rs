pub fn append_squares(v: &mut Vec<i32>) {
    let squares: Vec<i32> = v.iter().map(|x| x * x).collect();
    v.extend(squares);
}

pub fn double_all(xs: &mut [i32]) {
    for x in xs.iter_mut() {
        *x *= 2;
    }
}
