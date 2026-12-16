pub fn shout(s: String) -> String {
    format!("{}!", s.to_uppercase())
}

pub fn shout_ref(s: &String) -> String {
    format!("{}!", s.to_uppercase())
}
