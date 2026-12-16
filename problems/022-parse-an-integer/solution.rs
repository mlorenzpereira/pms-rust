pub fn parse_age(s: &str) -> Result<u8, String> {
    let n: i32 = s.trim().parse().map_err(|_| "not a number".to_string())?;
    if (0..=150).contains(&n) {
        Ok(n as u8)
    } else {
        Err("out of range".to_string())
    }
}
