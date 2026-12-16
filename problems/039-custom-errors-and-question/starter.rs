use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    MissingComma,
    TooManyParts,
    InvalidNumber(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}

impl std::error::Error for ParseError {}

fn parse_coord(s: &str) -> Result<i32, ParseError> {
    todo!()
}

pub fn parse_point(s: &str) -> Result<Point, ParseError> {
    todo!()
}
