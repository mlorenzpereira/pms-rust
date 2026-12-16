pub struct SplitOn<'a> {
    rest: Option<&'a str>,
    delim: char,
}

pub fn split_on(s: &str, delim: char) -> SplitOn<'_> {
    SplitOn { rest: Some(s), delim }
}

impl<'a> Iterator for SplitOn<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        let rest = self.rest.take()?;
        match rest.find(self.delim) {
            Some(i) => {
                self.rest = Some(&rest[i + self.delim.len_utf8()..]);
                Some(&rest[..i])
            }
            None => Some(rest),
        }
    }
}
