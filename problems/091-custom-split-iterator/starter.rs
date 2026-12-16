pub struct SplitOn<'a> {
    rest: Option<&'a str>,
    delim: char,
}

pub fn split_on(s: &str, delim: char) -> SplitOn<'_> {
    todo!()
}

impl<'a> Iterator for SplitOn<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        todo!()
    }
}
