pub struct Excerpt<'a> {
    pub text: &'a str,
}

impl<'a> Excerpt<'a> {
    pub fn new(text: &'a str) -> Excerpt<'a> {
        Excerpt { text }
    }

    pub fn first_sentence(&self) -> &'a str {
        let t: &'a str = self.text;
        match t.find(|c: char| matches!(c, '.' | '!' | '?')) {
            Some(i) => &t[..=i],
            None => t,
        }
    }

    pub fn words(&self) -> Vec<&'a str> {
        let t: &'a str = self.text;
        t.split_whitespace().collect()
    }
}

pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}
