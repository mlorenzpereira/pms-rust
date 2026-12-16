pub fn longest_word(s: &str) -> &str {
    let mut best: &str = "";
    for w in s.split_whitespace() {
        if w.chars().count() > best.chars().count() {
            best = w;
        }
    }
    best
}
