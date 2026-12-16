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
        match self {
            ParseError::MissingComma => write!(f, "expected 'x,y'"),
            ParseError::TooManyParts => write!(f, "too many commas"),
            ParseError::InvalidNumber(s) => write!(f, "invalid number: {}", s),
        }
    }
}

impl std::error::Error for ParseError {}

fn parse_coord(s: &str) -> Result<i32, ParseError> {
    s.trim()
        .parse::<i32>()
        .map_err(|_| ParseError::InvalidNumber(s.trim().to_string()))
}

pub fn parse_point(s: &str) -> Result<Point, ParseError> {
    let (a, b) = s.split_once(',').ok_or(ParseError::MissingComma)?;
    if b.contains(',') {
        return Err(ParseError::TooManyParts);
    }
    Ok(Point {
        x: parse_coord(a)?,
        y: parse_coord(b)?,
    })
}
