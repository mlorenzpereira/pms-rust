use std::collections::HashMap;
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    Str(String),
    Array(Vec<Value>),
    Object(HashMap<String, Value>),
}

pub fn parse(input: &str) -> Result<Value, String> {
    let mut it = input.chars().peekable();
    let v = parse_value(&mut it)?;
    skip_ws(&mut it);
    match it.next() {
        None => Ok(v),
        Some(c) => Err(format!("unexpected trailing character '{}'", c)),
    }
}

fn skip_ws(it: &mut Peekable<Chars<'_>>) {
    while matches!(it.peek(), Some(c) if c.is_whitespace()) {
        it.next();
    }
}

fn expect_word(it: &mut Peekable<Chars<'_>>, word: &str) -> Result<(), String> {
    for expected in word.chars() {
        match it.next() {
            Some(c) if c == expected => {}
            _ => return Err(format!("invalid literal, expected '{}'", word)),
        }
    }
    Ok(())
}

fn parse_value(it: &mut Peekable<Chars<'_>>) -> Result<Value, String> {
    skip_ws(it);
    match it.peek().copied() {
        None => Err("unexpected end of input".to_string()),
        Some('n') => {
            expect_word(it, "null")?;
            Ok(Value::Null)
        }
        Some('t') => {
            expect_word(it, "true")?;
            Ok(Value::Bool(true))
        }
        Some('f') => {
            expect_word(it, "false")?;
            Ok(Value::Bool(false))
        }
        Some('"') => Ok(Value::Str(parse_string(it)?)),
        Some('[') => parse_array(it),
        Some('{') => parse_object(it),
        Some(c) if c == '-' || c.is_ascii_digit() => parse_number(it),
        Some(c) => Err(format!("unexpected character '{}'", c)),
    }
}

fn parse_string(it: &mut Peekable<Chars<'_>>) -> Result<String, String> {
    it.next(); // opening quote
    let mut s = String::new();
    loop {
        match it.next() {
            None => return Err("unterminated string".to_string()),
            Some('"') => return Ok(s),
            Some('\\') => match it.next() {
                Some('"') => s.push('"'),
                Some('\\') => s.push('\\'),
                Some('/') => s.push('/'),
                Some('n') => s.push('\n'),
                Some('t') => s.push('\t'),
                Some('r') => s.push('\r'),
                Some(c) => return Err(format!("invalid escape '\\{}'", c)),
                None => return Err("unterminated string".to_string()),
            },
            Some(c) => s.push(c),
        }
    }
}

fn parse_number(it: &mut Peekable<Chars<'_>>) -> Result<Value, String> {
    let mut text = String::new();
    while let Some(&c) = it.peek() {
        if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E') {
            text.push(c);
            it.next();
        } else {
            break;
        }
    }
    text.parse::<f64>()
        .map(Value::Number)
        .map_err(|_| format!("invalid number '{}'", text))
}

fn parse_array(it: &mut Peekable<Chars<'_>>) -> Result<Value, String> {
    it.next(); // [
    let mut items = Vec::new();
    skip_ws(it);
    if it.peek() == Some(&']') {
        it.next();
        return Ok(Value::Array(items));
    }
    loop {
        items.push(parse_value(it)?);
        skip_ws(it);
        match it.next() {
            Some(',') => continue,
            Some(']') => return Ok(Value::Array(items)),
            other => return Err(format!("expected ',' or ']' in array, found {:?}", other)),
        }
    }
}

fn parse_object(it: &mut Peekable<Chars<'_>>) -> Result<Value, String> {
    it.next(); // {
    let mut map = HashMap::new();
    skip_ws(it);
    if it.peek() == Some(&'}') {
        it.next();
        return Ok(Value::Object(map));
    }
    loop {
        skip_ws(it);
        if it.peek() != Some(&'"') {
            return Err("expected string key in object".to_string());
        }
        let key = parse_string(it)?;
        skip_ws(it);
        if it.next() != Some(':') {
            return Err(format!("expected ':' after key '{}'", key));
        }
        let value = parse_value(it)?;
        map.insert(key, value);
        skip_ws(it);
        match it.next() {
            Some(',') => continue,
            Some('}') => return Ok(Value::Object(map)),
            other => return Err(format!("expected ',' or '}}' in object, found {:?}", other)),
        }
    }
}
