pub fn to_binary(n: u32) -> String {
    format!("{:b}", n)
}

pub fn from_binary(s: &str) -> Option<u32> {
    u32::from_str_radix(s, 2).ok()
}

pub fn to_hex(n: u32) -> String {
    format!("{:x}", n)
}

pub fn byte_to_binary(b: u8) -> String {
    format!("{:08b}", b)
}
