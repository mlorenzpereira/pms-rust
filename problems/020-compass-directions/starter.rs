#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub fn turn_left(self) -> Direction {
        todo!()
    }

    pub fn turn_right(self) -> Direction {
        todo!()
    }

    pub fn opposite(self) -> Direction {
        todo!()
    }
}
