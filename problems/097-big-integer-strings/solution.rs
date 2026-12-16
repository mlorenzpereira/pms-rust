fn to_digits(s: &str) -> Vec<u8> {
    s.bytes().rev().map(|b| b - b'0').collect()
}

fn from_digits(mut d: Vec<u8>) -> String {
    while d.len() > 1 && *d.last().unwrap() == 0 {
        d.pop();
    }
    if d.is_empty() {
        return "0".to_string();
    }
    d.iter().rev().map(|&x| (b'0' + x) as char).collect()
}

pub fn add_strings(a: &str, b: &str) -> String {
    let x = to_digits(a);
    let y = to_digits(b);
    let mut out = Vec::with_capacity(x.len().max(y.len()) + 1);
    let mut carry = 0u8;
    for i in 0..x.len().max(y.len()) {
        let s = x.get(i).copied().unwrap_or(0) + y.get(i).copied().unwrap_or(0) + carry;
        out.push(s % 10);
        carry = s / 10;
    }
    if carry > 0 {
        out.push(carry);
    }
    from_digits(out)
}

pub fn multiply_strings(a: &str, b: &str) -> String {
    let x = to_digits(a);
    let y = to_digits(b);
    let mut acc = vec![0u64; x.len() + y.len()];
    for (i, &p) in x.iter().enumerate() {
        for (j, &q) in y.iter().enumerate() {
            acc[i + j] += p as u64 * q as u64;
        }
    }
    let mut digits = Vec::with_capacity(acc.len() + 20);
    let mut carry = 0u64;
    for v in acc {
        let t = v + carry;
        digits.push((t % 10) as u8);
        carry = t / 10;
    }
    while carry > 0 {
        digits.push((carry % 10) as u8);
        carry /= 10;
    }
    from_digits(digits)
}
