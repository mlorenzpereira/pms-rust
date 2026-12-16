#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    pub fn new(width: u32, height: u32) -> Self {
        todo!()
    }

    pub fn area(&self) -> u32 {
        todo!()
    }

    pub fn perimeter(&self) -> u32 {
        todo!()
    }

    pub fn is_square(&self) -> bool {
        todo!()
    }

    pub fn can_hold(&self, other: &Rectangle) -> bool {
        todo!()
    }
}
