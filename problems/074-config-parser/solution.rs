use std::collections::HashMap;

pub fn parse_config(text: &str) -> Result<HashMap<String, String>, String> {
    let mut map = HashMap::new();
    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("line {}: missing '='", line_no))?;
        let key = key.trim();
        if key.is_empty() {
            return Err(format!("line {}: empty key", line_no));
        }
        map.insert(key.to_string(), value.trim().to_string());
    }
    Ok(map)
}
