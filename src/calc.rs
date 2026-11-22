//! Inline calculator: the root search evaluates arithmetic like "12*7" or "sqrt(2)/2".
//!
//! Supports + - * / ^ (also × ÷ x **), parentheses, postfix %, implicit multiplication
//! ("2pi", "3(4+1)"), the constants pi and e, and a few functions in radians.
//! A comma works as the decimal separator, as in "1,5 * 2".

use std::f64::consts::{E, PI};

/// Evaluates `input` as an arithmetic expression. Returns None when it is not one,
/// or when there is nothing to calculate (a bare number or constant).
pub fn evaluate(input: &str) -> Option<f64> {
    let tokens = tokenize(input)?;
    let mut p = Parser { tokens, pos: 0, worked: false };
    let value = p.expr()?;
    if p.pos != p.tokens.len() || !p.worked || !value.is_finite() {
        return None;
    }
    Some(value)
}

/// Formats a result without float noise: 0.1+0.2 gives "0.3", 1/3 gives "0.333333333333".
pub fn format(x: f64) -> String {
    const SIGNIFICANT: i32 = 12;
    if x == 0.0 {
        return "0".into();
    }
    let abs = x.abs();
    if !(1e-9..1e15).contains(&abs) {
        let s = format!("{:.*e}", (SIGNIFICANT - 1) as usize, x);
        let (mantissa, exp) = s.split_once('e').unwrap_or((&s, "0"));
        return format!("{}e{exp}", trim_zeros(mantissa));
    }
    let digits = abs.log10().floor() as i32 + 1;
    let decimals = (SIGNIFICANT - digits).clamp(0, SIGNIFICANT) as usize;
    let s = format!("{:.*}", decimals, x);
    match trim_zeros(&s) {
        "-0" => "0".into(),
        t => t.to_string(),
    }
}

fn trim_zeros(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Num(f64),
    Ident(String),
    Op(char),
    Open,
    Close,
}

fn tokenize(s: &str) -> Option<Vec<Token>> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || (matches!(c, '.' | ',') && next.is_some_and(|n| n.is_ascii_digit())) {
            let mut num = String::new();
            while i < chars.len() && (chars[i].is_ascii_digit() || matches!(chars[i], '.' | ',')) {
                num.push(if chars[i] == ',' { '.' } else { chars[i] });
                i += 1;
            }
            out.push(Token::Num(num.parse().ok()?));
        } else if c.is_alphabetic() {
            let mut name = String::new();
            while i < chars.len() && chars[i].is_alphabetic() {
                name.extend(chars[i].to_lowercase());
                i += 1;
            }
            out.push(if name == "x" { Token::Op('*') } else { Token::Ident(name) });
        } else {
            out.push(match c {
                '+' => Token::Op('+'),
                '-' | '−' => Token::Op('-'),
                '*' if next == Some('*') => {
                    i += 1;
                    Token::Op('^')
                }
                '*' | '×' | '·' => Token::Op('*'),
                '/' | '÷' => Token::Op('/'),
                '^' => Token::Op('^'),
                '%' => Token::Op('%'),
                '(' => Token::Open,
                ')' => Token::Close,
                _ => return None,
            });
            i += 1;
        }
    }
    Some(out)
}

fn function(name: &str) -> Option<fn(f64) -> f64> {
    Some(match name {
        "sqrt" => f64::sqrt,
        "cbrt" => f64::cbrt,
        "abs" => f64::abs,
        "ln" => f64::ln,
        "log" => f64::log10,
        "exp" => f64::exp,
        "sin" => f64::sin,
        "cos" => f64::cos,
        "tan" => f64::tan,
        "asin" => f64::asin,
        "acos" => f64::acos,
        "atan" => f64::atan,
        "round" => f64::round,
        "floor" => f64::floor,
        "ceil" => f64::ceil,
        _ => return None,
    })
}

/// Recursive descent, lowest precedence first: + -, then * / (and implicit), unary -, ^, postfix %.
struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    /// Set once an operator or function was applied, so a bare "42" is not shown as a result.
    worked: bool,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn eat_op(&mut self, op: char) -> bool {
        if self.peek() == Some(&Token::Op(op)) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expr(&mut self) -> Option<f64> {
        let mut v = self.term()?;
        loop {
            if self.eat_op('+') {
                v += self.term()?;
            } else if self.eat_op('-') {
                v -= self.term()?;
            } else {
                return Some(v);
            }
            self.worked = true;
        }
    }

    fn term(&mut self) -> Option<f64> {
        let mut v = self.unary()?;
        loop {
            if self.eat_op('*') {
                v *= self.unary()?;
            } else if self.eat_op('/') {
                v /= self.unary()?;
            } else if matches!(self.peek(), Some(Token::Open | Token::Ident(_))) {
                v *= self.power()?;
            } else {
                return Some(v);
            }
            self.worked = true;
        }
    }

    fn unary(&mut self) -> Option<f64> {
        if self.eat_op('-') {
            return Some(-self.unary()?);
        }
        if self.eat_op('+') {
            return self.unary();
        }
        self.power()
    }

    /// Right-associative, and binds tighter than unary minus: -2^2 is -4.
    fn power(&mut self) -> Option<f64> {
        let base = self.postfix()?;
        if self.eat_op('^') {
            self.worked = true;
            return Some(base.powf(self.unary()?));
        }
        Some(base)
    }

    fn postfix(&mut self) -> Option<f64> {
        let mut v = self.primary()?;
        while self.eat_op('%') {
            v /= 100.0;
            self.worked = true;
        }
        Some(v)
    }

    fn primary(&mut self) -> Option<f64> {
        match self.peek()?.clone() {
            Token::Num(n) => {
                self.pos += 1;
                Some(n)
            }
            Token::Open => {
                self.pos += 1;
                let v = self.expr()?;
                // A missing ")" at the very end is accepted, so results show while typing.
                match self.peek() {
                    Some(Token::Close) => self.pos += 1,
                    None => {}
                    Some(_) => return None,
                }
                Some(v)
            }
            Token::Ident(name) => {
                self.pos += 1;
                match name.as_str() {
                    "pi" | "π" => Some(PI),
                    "e" => Some(E),
                    _ => {
                        let f = function(&name)?;
                        let arg = self.postfix()?;
                        self.worked = true;
                        Some(f(arg))
                    }
                }
            }
            Token::Op(_) | Token::Close => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc(s: &str) -> Option<String> {
        evaluate(s).map(format)
    }

    #[test]
    fn arithmetic() {
        assert_eq!(calc("12*7").as_deref(), Some("84"));
        assert_eq!(calc("2 + 3 * 4").as_deref(), Some("14"));
        assert_eq!(calc("(1+2)*3").as_deref(), Some("9"));
        assert_eq!(calc("2^3^2").as_deref(), Some("512"));
        assert_eq!(calc("2**3").as_deref(), Some("8"));
        assert_eq!(calc("-2^2").as_deref(), Some("-4"));
        assert_eq!(calc("10 - -3").as_deref(), Some("13"));
        assert_eq!(calc("7 / 2").as_deref(), Some("3.5"));
        assert_eq!(calc("2x3").as_deref(), Some("6"));
        assert_eq!(calc("6 ÷ 4 × 2").as_deref(), Some("3"));
        assert_eq!(calc("1,5 * 2").as_deref(), Some("3"));
        assert_eq!(calc("200 * 15%").as_deref(), Some("30"));
        assert_eq!(calc("3(4+1)").as_deref(), Some("15"));
        assert_eq!(calc("(1+2").as_deref(), Some("3"));
    }

    #[test]
    fn functions_and_constants() {
        assert_eq!(calc("sqrt(16)").as_deref(), Some("4"));
        assert_eq!(calc("sqrt 16 + 1").as_deref(), Some("5"));
        assert_eq!(calc("sqrt(16)^2").as_deref(), Some("16"));
        assert_eq!(calc("2pi").as_deref(), Some("6.28318530718"));
        assert_eq!(calc("log(1000)").as_deref(), Some("3"));
        assert_eq!(calc("cos(pi)").as_deref(), Some("-1"));
    }

    #[test]
    fn not_a_calculation() {
        for s in ["", "42", "pi", "e", "quit", "clipboard history", "sin", "1/0", "2+", "1..2+1", "(1+2))"] {
            assert_eq!(calc(s), None, "{s:?}");
        }
    }

    #[test]
    fn formatting() {
        assert_eq!(format(0.1 + 0.2), "0.3");
        assert_eq!(format(1.0 / 3.0), "0.333333333333");
        assert_eq!(format(-0.0), "0");
        assert_eq!(format(1e20), "1e20");
        assert_eq!(format(1.5e-12), "1.5e-12");
        assert_eq!(format(123456789.0), "123456789");
    }
}
