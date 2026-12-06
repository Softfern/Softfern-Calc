//! Safe mathematical expression engine.
//!
//! Input is tokenised and parsed into an AST, then evaluated with `Decimal`
//! arithmetic. User input is never passed to a scripting language or executed
//! as code. Scientific functions fall back to `f64` (see `scientific`).

use std::fmt;
use std::str::FromStr;

use rust_decimal::prelude::*;
use rust_decimal::{Decimal, RoundingStrategy};

use super::scientific::{self, AngleMode};

pub type CalcResult<T> = Result<T, CalcError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcError {
    EmptyExpression,
    InvalidCharacter(char),
    InvalidNumber(String),
    UnexpectedToken(String),
    MissingOperand,
    UnbalancedParentheses,
    DivisionByZero,
    Overflow,
    Domain(String),
    UnknownFunction(String),
    UnknownConstant(String),
    InvalidArgument(String),
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyExpression => write!(f, "Enter an expression"),
            Self::InvalidCharacter(c) => write!(f, "Invalid character '{c}'"),
            Self::InvalidNumber(value) => write!(f, "Invalid number '{value}'"),
            Self::UnexpectedToken(value) => write!(f, "Unexpected token near '{value}'"),
            Self::MissingOperand => write!(f, "Missing operand"),
            Self::UnbalancedParentheses => write!(f, "Unbalanced parentheses"),
            Self::DivisionByZero => write!(f, "Cannot divide by zero"),
            Self::Overflow => write!(f, "Result is too large"),
            Self::Domain(message) => write!(f, "{message}"),
            Self::UnknownFunction(name) => write!(f, "Unknown function '{name}'"),
            Self::UnknownConstant(name) => write!(f, "Unknown constant '{name}'"),
            Self::InvalidArgument(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for CalcError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum RoundingMode {
    #[default]
    HalfUp,
    HalfEven,
    Down,
    Up,
}

impl fmt::Display for RoundingMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

impl RoundingMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::HalfUp => "Half up",
            Self::HalfEven => "Half even",
            Self::Down => "Truncate",
            Self::Up => "Away from zero",
        }
    }

    pub const fn all() -> &'static [Self] {
        &[Self::HalfUp, Self::HalfEven, Self::Down, Self::Up]
    }

    fn strategy(self) -> RoundingStrategy {
        match self {
            Self::HalfUp => RoundingStrategy::MidpointAwayFromZero,
            Self::HalfEven => RoundingStrategy::MidpointNearestEven,
            Self::Down => RoundingStrategy::ToZero,
            Self::Up => RoundingStrategy::AwayFromZero,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvalContext {
    pub angle: AngleMode,
    pub precision: u32,
    pub rounding: RoundingMode,
}

impl Default for EvalContext {
    fn default() -> Self {
        Self {
            angle: AngleMode::Degrees,
            precision: 10,
            rounding: RoundingMode::HalfUp,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(Decimal),
    Ident(String),
    Plus,
    Minus,
    Mul,
    Div,
    Pow,
    Percent,
    Fact,
    LParen,
    RParen,
    Comma,
}

impl Token {
    fn describe(&self) -> String {
        match self {
            Self::Number(value) => value.to_string(),
            Self::Ident(name) => name.clone(),
            Self::Plus => "+".to_owned(),
            Self::Minus => "-".to_owned(),
            Self::Mul => "*".to_owned(),
            Self::Div => "/".to_owned(),
            Self::Pow => "^".to_owned(),
            Self::Percent => "%".to_owned(),
            Self::Fact => "!".to_owned(),
            Self::LParen => "(".to_owned(),
            Self::RParen => ")".to_owned(),
            Self::Comma => ",".to_owned(),
        }
    }
}

fn tokenize(input: &str) -> CalcResult<Vec<Token>> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            let mut dots = 0;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                if chars[i] == '.' {
                    dots += 1;
                    if dots > 1 {
                        return Err(CalcError::InvalidNumber(
                            "multiple decimal points".to_owned(),
                        ));
                    }
                }
                i += 1;
            }
            let mut text: String = chars[start..i].iter().collect();
            if i < chars.len() && matches!(chars[i], 'e' | 'E') {
                let exponent_start = i;
                let mut j = i + 1;
                if j < chars.len() && matches!(chars[j], '+' | '-') {
                    j += 1;
                }
                let digits_start = j;
                while j < chars.len() && chars[j].is_ascii_digit() {
                    j += 1;
                }
                if j > digits_start {
                    text.push('e');
                    text.extend(chars[exponent_start + 1..j].iter());
                    i = j;
                }
            }
            let value = if text.contains('e') || text.contains('E') {
                Decimal::from_scientific(&text)
            } else {
                Decimal::from_str(&text)
            }
            .map_err(|_| CalcError::InvalidNumber(text.clone()))?;
            tokens.push(Token::Number(value));
            continue;
        }
        if c.is_alphabetic() || c == 'π' || c == 'τ' || c == '_' {
            let start = i;
            while i < chars.len()
                && (chars[i].is_alphanumeric() || matches!(chars[i], '_' | 'π' | 'τ'))
            {
                i += 1;
            }
            let name: String = chars[start..i].iter().collect();
            tokens.push(Token::Ident(name.to_lowercase()));
            continue;
        }

        let token = match c {
            '+' => Token::Plus,
            '-' | '−' => Token::Minus,
            '*' | '×' | '·' => Token::Mul,
            '/' | '÷' => Token::Div,
            '^' => Token::Pow,
            '%' => Token::Percent,
            '!' => Token::Fact,
            '(' => Token::LParen,
            ')' => Token::RParen,
            ',' => Token::Comma,
            other => return Err(CalcError::InvalidCharacter(other)),
        };
        tokens.push(token);
        i += 1;
    }
    Ok(tokens)
}

#[derive(Debug, Clone)]
enum Node {
    Number(Decimal),
    Constant(String),
    Negate(Box<Node>),
    Binary(char, Box<Node>, Box<Node>),
    Percent(Box<Node>),
    Factorial(Box<Node>),
    Function(String, Vec<Node>),
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn advance(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.position).cloned();
        if token.is_some() {
            self.position += 1;
        }
        token
    }

    fn parse(mut self) -> CalcResult<Node> {
        if self.tokens.is_empty() {
            return Err(CalcError::EmptyExpression);
        }
        let node = self.expression()?;
        if let Some(token) = self.peek() {
            return Err(CalcError::UnexpectedToken(token.describe()));
        }
        Ok(node)
    }

    fn expression(&mut self) -> CalcResult<Node> {
        let mut left = self.term()?;
        loop {
            let operator = match self.peek() {
                Some(Token::Plus) => '+',
                Some(Token::Minus) => '-',
                _ => break,
            };
            self.advance();
            let right = self.term()?;
            left = Node::Binary(operator, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn term(&mut self) -> CalcResult<Node> {
        let mut left = self.unary()?;
        loop {
            let operator = match self.peek() {
                Some(Token::Mul) => '*',
                Some(Token::Div) => '/',
                // Implicit multiplication: 2(3+4), 2pi, 3sqrt(4)
                Some(Token::Number(_)) | Some(Token::Ident(_)) | Some(Token::LParen) => '*',
                _ => break,
            };
            if !matches!(self.peek(), Some(Token::Mul) | Some(Token::Div)) {
                // Do not consume implicit multiplication tokens.
            } else {
                self.advance();
            }
            let right = self.unary()?;
            left = Node::Binary(operator, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn unary(&mut self) -> CalcResult<Node> {
        match self.peek() {
            Some(Token::Minus) => {
                self.advance();
                Ok(Node::Negate(Box::new(self.unary()?)))
            }
            Some(Token::Plus) => {
                self.advance();
                self.unary()
            }
            _ => self.power(),
        }
    }

    fn power(&mut self) -> CalcResult<Node> {
        let base = self.postfix()?;
        if matches!(self.peek(), Some(Token::Pow)) {
            self.advance();
            let exponent = self.unary()?;
            return Ok(Node::Binary('^', Box::new(base), Box::new(exponent)));
        }
        Ok(base)
    }

    fn postfix(&mut self) -> CalcResult<Node> {
        let mut node = self.primary()?;
        loop {
            match self.peek() {
                Some(Token::Percent) => {
                    self.advance();
                    node = Node::Percent(Box::new(node));
                }
                Some(Token::Fact) => {
                    self.advance();
                    node = Node::Factorial(Box::new(node));
                }
                _ => break,
            }
        }
        Ok(node)
    }

    fn primary(&mut self) -> CalcResult<Node> {
        match self.advance() {
            Some(Token::Number(value)) => Ok(Node::Number(value)),
            Some(Token::Ident(name)) => {
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.advance();
                    let mut args = vec![self.expression()?];
                    while matches!(self.peek(), Some(Token::Comma)) {
                        self.advance();
                        args.push(self.expression()?);
                    }
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        return Err(CalcError::UnbalancedParentheses);
                    }
                    self.advance();
                    return Ok(Node::Function(name, args));
                }
                if scientific::is_function(&name) {
                    return Ok(Node::Function(name, vec![self.unary()?]));
                }
                Ok(Node::Constant(name))
            }
            Some(Token::LParen) => {
                let node = self.expression()?;
                if !matches!(self.peek(), Some(Token::RParen)) {
                    return Err(CalcError::UnbalancedParentheses);
                }
                self.advance();
                Ok(node)
            }
            Some(Token::RParen) => Err(CalcError::UnexpectedToken(")".to_owned())),
            Some(token) => Err(CalcError::UnexpectedToken(token.describe())),
            None => Err(CalcError::MissingOperand),
        }
    }
}

fn constant(name: &str) -> CalcResult<Decimal> {
    match name {
        "π" | "pi" => Decimal::from_f64(std::f64::consts::PI).ok_or(CalcError::Overflow),
        "τ" | "tau" => Decimal::from_f64(std::f64::consts::TAU).ok_or(CalcError::Overflow),
        "e" => Decimal::from_f64(std::f64::consts::E).ok_or(CalcError::Overflow),
        "phi" => Decimal::from_f64(1.618_033_988_749_895).ok_or(CalcError::Overflow),
        _ => Err(CalcError::UnknownConstant(name.to_owned())),
    }
}

fn checked(left: Decimal, operator: char, right: Decimal) -> CalcResult<Decimal> {
    let result = match operator {
        '+' => left.checked_add(right),
        '-' => left.checked_sub(right),
        '*' => left.checked_mul(right),
        '/' => {
            if right.is_zero() {
                return Err(CalcError::DivisionByZero);
            }
            left.checked_div(right)
        }
        '^' => return power(left, right),
        _ => None,
    };
    result.ok_or(CalcError::Overflow)
}

fn power(base: Decimal, exponent: Decimal) -> CalcResult<Decimal> {
    if exponent.is_integer() {
        let integer = exponent.to_i32().ok_or(CalcError::Overflow)?;
        if integer.abs() > 10_000 {
            return Err(CalcError::Overflow);
        }
        let mut result = Decimal::ONE;
        for _ in 0..integer.unsigned_abs() {
            result = result.checked_mul(base).ok_or(CalcError::Overflow)?;
        }
        if integer < 0 {
            if result.is_zero() {
                return Err(CalcError::DivisionByZero);
            }
            return Decimal::ONE.checked_div(result).ok_or(CalcError::Overflow);
        }
        return Ok(result);
    }

    let base_f = base.to_f64().ok_or(CalcError::Overflow)?;
    let exponent_f = exponent.to_f64().ok_or(CalcError::Overflow)?;
    if base_f < 0.0 {
        return Err(CalcError::Domain(
            "fractional powers of negative numbers are undefined".to_owned(),
        ));
    }
    let result = base_f.powf(exponent_f);
    if !result.is_finite() {
        return Err(CalcError::Overflow);
    }
    Decimal::from_f64(result).ok_or(CalcError::Overflow)
}

fn factorial(value: Decimal) -> CalcResult<Decimal> {
    let number = value.to_f64().ok_or(CalcError::Overflow)?;
    if number < 0.0 || number.fract() != 0.0 {
        return Err(CalcError::InvalidArgument(
            "factorial needs a non-negative integer".to_owned(),
        ));
    }
    if number > 170.0 {
        return Err(CalcError::Overflow);
    }
    let mut result = 1.0_f64;
    for n in 2..=number as u64 {
        result *= n as f64;
        if !result.is_finite() {
            return Err(CalcError::Overflow);
        }
    }
    Decimal::from_f64(result).ok_or(CalcError::Overflow)
}

impl Node {
    fn eval(&self, context: &EvalContext) -> CalcResult<Decimal> {
        match self {
            Self::Number(value) => Ok(*value),
            Self::Constant(name) => constant(name),
            Self::Negate(value) => value
                .eval(context)?
                .checked_mul(Decimal::NEGATIVE_ONE)
                .ok_or(CalcError::Overflow),
            Self::Factorial(value) => factorial(value.eval(context)?),
            Self::Percent(value) => {
                let value = value.eval(context)?;
                value.checked_div(dec!(100)).ok_or(CalcError::Overflow)
            }
            Self::Function(name, args) => {
                let values = args
                    .iter()
                    .map(|arg| arg.eval(context))
                    .collect::<CalcResult<Vec<_>>>()?;
                scientific::eval_function(name, &values, context.angle)
            }
            Self::Binary(operator, left_node, right_node) => {
                let left = left_node.eval(context)?;

                // Contextual percentage: `200 + 10%` means 200 + 10% of 200.
                if let Self::Percent(inner) = right_node.as_ref() {
                    let percent = inner.eval(context)?;
                    let part = left
                        .checked_mul(percent)
                        .and_then(|value| value.checked_div(dec!(100)))
                        .ok_or(CalcError::Overflow)?;
                    return match operator {
                        '+' | '-' => {
                            if *operator == '+' {
                                left.checked_add(part).ok_or(CalcError::Overflow)
                            } else {
                                left.checked_sub(part).ok_or(CalcError::Overflow)
                            }
                        }
                        '*' => Ok(part),
                        '/' => checked(left, '/', part),
                        _ => Err(CalcError::UnexpectedToken("%".to_owned())),
                    };
                }

                let right = right_node.eval(context)?;
                checked(left, *operator, right)
            }
        }
    }
}

/// Parses and evaluates an expression. No code execution is involved.
pub fn evaluate(expression: &str, context: &EvalContext) -> CalcResult<Decimal> {
    let expression = expression.trim();
    if expression.is_empty() {
        return Err(CalcError::EmptyExpression);
    }
    let tokens = tokenize(expression)?;
    let node = Parser::new(tokens).parse()?;
    let value = node.eval(context)?;
    if context.precision <= 28 {
        Ok(value.round_dp_with_strategy(context.precision, context.rounding.strategy()))
    } else {
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(expression: &str) -> Decimal {
        evaluate(expression, &EvalContext::default()).unwrap()
    }

    #[test]
    fn operator_precedence_and_parentheses() {
        assert_eq!(eval("2 + 3 * 4"), dec!(14));
        assert_eq!(eval("(2 + 3) * 4"), dec!(20));
        assert_eq!(eval("2 + 3 * 4 - 6 / 3"), dec!(12));
        assert_eq!(eval("2 ^ 3 ^ 2"), dec!(512));
        assert_eq!(eval("-2 ^ 2"), dec!(-4));
        assert_eq!(eval("2 ^ -3"), dec!(0.125));
    }

    #[test]
    fn decimals_are_exact() {
        assert_eq!(eval("0.1 + 0.2"), dec!(0.3));
        assert_eq!(eval("1.2345 * 10000"), dec!(12345));
        assert_eq!(eval("1e3 + 2.5e-1"), dec!(1000.25));
    }

    #[test]
    fn negative_numbers_and_implicit_multiplication() {
        assert_eq!(eval("-5 + 3"), dec!(-2));
        assert_eq!(eval("2(3 + 4)"), dec!(14));
        assert_eq!(
            eval("3pi"),
            evaluate("pi", &EvalContext::default()).unwrap() * dec!(3)
        );
    }

    #[test]
    fn percentages() {
        assert_eq!(eval("10%"), dec!(0.1));
        assert_eq!(eval("200 + 10%"), dec!(220));
        assert_eq!(eval("200 - 10%"), dec!(180));
        assert_eq!(eval("50 * 10%"), dec!(5));
    }

    #[test]
    fn factorial_and_constants() {
        assert_eq!(eval("5!"), dec!(120));
        assert_eq!(eval("0!"), dec!(1));
        assert!(matches!(
            evaluate("(-1)!", &EvalContext::default()),
            Err(CalcError::InvalidArgument(_))
        ));
    }

    #[test]
    fn errors() {
        assert!(matches!(
            evaluate("", &EvalContext::default()),
            Err(CalcError::EmptyExpression)
        ));
        assert!(matches!(
            evaluate("1 / 0", &EvalContext::default()),
            Err(CalcError::DivisionByZero)
        ));
        assert!(matches!(
            evaluate("(2 + 3", &EvalContext::default()),
            Err(CalcError::UnbalancedParentheses)
        ));
        assert!(matches!(
            evaluate("2 +", &EvalContext::default()),
            Err(CalcError::MissingOperand)
        ));
        assert!(matches!(
            evaluate("2 & 3", &EvalContext::default()),
            Err(CalcError::InvalidCharacter('&'))
        ));
        assert!(matches!(
            evaluate("foo(2)", &EvalContext::default()),
            Err(CalcError::UnknownFunction(_))
        ));
    }

    #[test]
    fn rounding_modes() {
        let context = EvalContext {
            precision: 2,
            rounding: RoundingMode::HalfUp,
            ..EvalContext::default()
        };
        assert_eq!(evaluate("1.005", &context).unwrap(), dec!(1.01));
        let context = EvalContext {
            rounding: RoundingMode::Down,
            ..context
        };
        assert_eq!(evaluate("1.009", &context).unwrap(), dec!(1));
    }

    #[test]
    fn overflow_is_an_error_not_a_panic() {
        assert!(matches!(
            evaluate("79228162514264337593543950335 * 2", &EvalContext::default()),
            Err(CalcError::Overflow)
        ));
    }
}
