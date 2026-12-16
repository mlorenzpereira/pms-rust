pub fn safe_div(a: i32, b: i32) -> Option<i32> {
    a.checked_div(b)
}
