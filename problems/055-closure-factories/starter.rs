pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |_x: i32| -> i32 { todo!() }
}

pub fn make_multiplier(n: i32) -> impl Fn(i32) -> i32 {
    move |_x: i32| -> i32 { todo!() }
}

pub fn compose<F, G>(f: F, g: G) -> impl Fn(i32) -> i32
where
    F: Fn(i32) -> i32,
    G: Fn(i32) -> i32,
{
    move |_x: i32| -> i32 { todo!() }
}
