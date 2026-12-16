pub fn decode(s: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut count: usize = 0;
    let mut has_digits = false;
    for c in s.chars() {
        if let Some(d) = c.to_digit(10) {
            count = count * 10 + d as usize;
            has_digits = true;
        } else {
            if !has_digits {
                return Err(format!("missing count before '{}'", c));
            }
            if count == 0 {
                return Err(format!("zero count before '{}'", c));
            }
            for _ in 0..count {
                out.push(c);
            }
            count = 0;
            has_digits = false;
        }
    }
    if has_digits {
        return Err("count without a character".to_string());
    }
    Ok(out)
}
