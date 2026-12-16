pub fn greet(name: &str) -> String {
    if name.is_empty() {
        "Hello, world!".to_string()
    } else {
        format!("Hello, {}!", name)
    }
}
