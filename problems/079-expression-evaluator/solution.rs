#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(i64),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
}

fn overflow<T>(v: Option<T>) -> Result<T, String> {
    v.ok_or_else(|| "integer overflow".to_string())
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();
    while let Some(&c) = chars.peek() {
        match c {
            ' ' | '\t' => {
                chars.next();
            }
            '0'..='9' => {
                let mut n: i64 = 0;
                while let Some(&d) = chars.peek() {
                    let Some(v) = d.to_digit(10) else { break };
                    n = overflow(n.checked_mul(10).and_then(|x| x.checked_add(v as i64)))?;
                    chars.next();
                }
                tokens.push(Token::Num(n));
            }
            '+' => {
                chars.next();
                tokens.push(Token::Plus);
            }
            '-' => {
                chars.next();
                tokens.push(Token::Minus);
            }
            '*' => {
                chars.next();
                tokens.push(Token::Star);
            }
            '/' => {
                chars.next();
                tokens.push(Token::Slash);
            }
            '(' => {
                chars.next();
                tokens.push(Token::LParen);
            }
            ')' => {
                chars.next();
                tokens.push(Token::RParen);
            }
            other => return Err(format!("unexpected character '{}'", other)),
        }
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).cloned()
    }

    fn advance(&mut self) -> Option<Token> {
        let t = self.peek();
        self.pos += 1;
        t
    }

    // expr := term (('+' | '-') term)*
    fn expr(&mut self) -> Result<i64, String> {
        let mut value = self.term()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.advance();
                    let rhs = self.term()?;
                    value = overflow(value.checked_add(rhs))?;
                }
                Some(Token::Minus) => {
                    self.advance();
                    let rhs = self.term()?;
                    value = overflow(value.checked_sub(rhs))?;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    // term := factor (('*' | '/') factor)*
    fn term(&mut self) -> Result<i64, String> {
        let mut value = self.factor()?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.advance();
                    let rhs = self.factor()?;
                    value = overflow(value.checked_mul(rhs))?;
                }
                Some(Token::Slash) => {
                    self.advance();
                    let rhs = self.factor()?;
                    if rhs == 0 {
                        return Err("division by zero".to_string());
                    }
                    value = overflow(value.checked_div(rhs))?;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    // factor := NUM | '-' factor | '(' expr ')'
    fn factor(&mut self) -> Result<i64, String> {
        match self.advance() {
            Some(Token::Num(n)) => Ok(n),
            Some(Token::Minus) => {
                let v = self.factor()?;
                overflow(v.checked_neg())
            }
            Some(Token::LParen) => {
                let v = self.expr()?;
                match self.advance() {
                    Some(Token::RParen) => Ok(v),
                    _ => Err("expected ')'".to_string()),
                }
            }
            Some(t) => Err(format!("unexpected token {:?}", t)),
            None => Err("unexpected end of input".to_string()),
        }
    }
}

pub fn eval(input: &str) -> Result<i64, String> {
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        return Err("empty expression".to_string());
    }
    let mut parser = Parser { tokens, pos: 0 };
    let value = parser.expr()?;
    if let Some(t) = parser.peek() {
        return Err(format!("unexpected token {:?}", t));
    }
    Ok(value)
}
