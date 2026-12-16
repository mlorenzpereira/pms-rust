pub struct Excerpt<'a> {
    pub text: &'a str,
}

impl<'a> Excerpt<'a> {
    pub fn new(text: &'a str) -> Excerpt<'a> {
        Excerpt { text }
    }

    pub fn first_sentence(&self) -> &'a str {
        todo!()
    }

    pub fn words(&self) -> Vec<&'a str> {
        todo!()
    }
}

pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}
