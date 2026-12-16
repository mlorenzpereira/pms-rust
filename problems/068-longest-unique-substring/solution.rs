use std::collections::HashMap;

pub fn length_of_longest_substring(s: &str) -> usize {
    let mut last: HashMap<char, usize> = HashMap::new();
    let mut start = 0usize;
    let mut best = 0usize;
    for (i, c) in s.chars().enumerate() {
        if let Some(&j) = last.get(&c) {
            if j >= start {
                start = j + 1;
            }
        }
        last.insert(c, i);
        best = best.max(i + 1 - start);
    }
    best
}
