fn shift_text(text: &str, shift: u8) -> String {
    let s = shift % 26;
    text.chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                let base = if c.is_ascii_lowercase() { b'a' } else { b'A' };
                let offset = (c as u8 - base + s) % 26;
                (base + offset) as char
            } else {
                c
            }
        })
        .collect()
}

pub fn encrypt(text: &str, shift: u8) -> String {
    shift_text(text, shift)
}

pub fn decrypt(text: &str, shift: u8) -> String {
    shift_text(text, (26 - shift % 26) % 26)
}
