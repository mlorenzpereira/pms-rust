pub struct Fib {
    a: u128,
    b: u128,
}

impl Fib {
    pub fn new() -> Self {
        Fib { a: 0, b: 1 }
    }
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        if self.a > u64::MAX as u128 {
            return None;
        }
        let out = self.a as u64;
        let sum = self.a + self.b;
        self.a = self.b;
        self.b = sum;
        Some(out)
    }
}
