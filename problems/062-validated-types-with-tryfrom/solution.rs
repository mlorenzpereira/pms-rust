#[derive(Debug, PartialEq)]
pub enum ValidationError {
    NotEven(i64),
    OutOfRange(i64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EvenNumber(i64);

impl EvenNumber {
    pub fn value(&self) -> i64 {
        self.0
    }
}

impl TryFrom<i64> for EvenNumber {
    type Error = ValidationError;

    fn try_from(n: i64) -> Result<Self, Self::Error> {
        if n % 2 == 0 {
            Ok(EvenNumber(n))
        } else {
            Err(ValidationError::NotEven(n))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Percentage(u8);

impl Percentage {
    pub fn value(&self) -> u8 {
        self.0
    }
}

impl TryFrom<i64> for Percentage {
    type Error = ValidationError;

    fn try_from(n: i64) -> Result<Self, Self::Error> {
        if (0..=100).contains(&n) {
            Ok(Percentage(n as u8))
        } else {
            Err(ValidationError::OutOfRange(n))
        }
    }
}
