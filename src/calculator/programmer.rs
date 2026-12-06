//! Integer arithmetic for the programmer calculator.
//!
//! Values are masked to the selected word size. Fixed-width overflow wraps,
//! matching the behaviour users expect from programmer calculators.

use std::fmt;

use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;

use super::engine::CalcError;

pub type IntResult<T> = Result<T, CalcError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Base {
    Binary,
    Octal,
    #[default]
    Decimal,
    Hexadecimal,
}

impl fmt::Display for Base {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

impl Base {
    pub const fn radix(self) -> u32 {
        match self {
            Self::Binary => 2,
            Self::Octal => 8,
            Self::Decimal => 10,
            Self::Hexadecimal => 16,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Binary => "BIN",
            Self::Octal => "OCT",
            Self::Decimal => "DEC",
            Self::Hexadecimal => "HEX",
        }
    }

    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Binary => "0b",
            Self::Octal => "0o",
            Self::Decimal => "",
            Self::Hexadecimal => "0x",
        }
    }

    pub const fn all() -> &'static [Self] {
        &[Self::Binary, Self::Octal, Self::Decimal, Self::Hexadecimal]
    }

    /// Accepts a key for this base, including digits from other bases when a
    /// prefix (`0x`, `0b`, `0o`) starts the current token.
    pub fn digit_value(self, character: char) -> Option<u8> {
        character.to_digit(self.radix()).map(|value| value as u8)
    }

    pub fn is_digit(self, character: char) -> bool {
        self.digit_value(character).is_some()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum BitWidth {
    Bits8,
    Bits16,
    Bits32,
    #[default]
    Bits64,
}

impl fmt::Display for BitWidth {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

impl BitWidth {
    pub const fn bits(self) -> u32 {
        match self {
            Self::Bits8 => 8,
            Self::Bits16 => 16,
            Self::Bits32 => 32,
            Self::Bits64 => 64,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Bits8 => "8-bit",
            Self::Bits16 => "16-bit",
            Self::Bits32 => "32-bit",
            Self::Bits64 => "64-bit",
        }
    }

    pub const fn all() -> &'static [Self] {
        &[Self::Bits8, Self::Bits16, Self::Bits32, Self::Bits64]
    }

    pub const fn mask(self) -> u128 {
        (1_u128 << (self.bits() - 1)) * 2 - 1
    }

    fn normalize(self, value: i128) -> i128 {
        let mask = self.mask() as i128;
        let masked = value & mask;
        let sign_bit = 1_i128 << (self.bits() - 1);
        if masked & sign_bit != 0 {
            masked - (sign_bit * 2)
        } else {
            masked
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(i128),
    Plus,
    Minus,
    Mul,
    Div,
    Mod,
    And,
    Or,
    Xor,
    Not,
    Shl,
    Shr,
    LParen,
    RParen,
}

fn tokenize(input: &str, base: Base, width: BitWidth, signed: bool) -> IntResult<Vec<Token>> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '0'
            && i + 1 < chars.len()
            && matches!(chars[i + 1], 'x' | 'X' | 'b' | 'B' | 'o' | 'O')
        {
            let explicit = match chars[i + 1].to_ascii_lowercase() {
                'x' => Base::Hexadecimal,
                'b' => Base::Binary,
                _ => Base::Octal,
            };
            i += 2;
            let start = i;
            let mut value = 0_u128;
            while i < chars.len() {
                let Some(digit) = explicit.digit_value(chars[i]) else {
                    break;
                };
                value = value
                    .checked_mul(explicit.radix() as u128)
                    .and_then(|number| number.checked_add(digit as u128))
                    .ok_or(CalcError::Overflow)?;
                i += 1;
            }
            if i == start {
                return Err(CalcError::InvalidNumber("empty numeric prefix".to_owned()));
            }
            tokens.push(Token::Number(normalize_literal(value, width, signed)));
            continue;
        }
        if let Some(digit) = base.digit_value(c) {
            let mut value = digit as u128;
            i += 1;
            while i < chars.len() {
                match base.digit_value(chars[i]) {
                    Some(next) => {
                        value = value
                            .checked_mul(base.radix() as u128)
                            .and_then(|number| number.checked_add(next as u128))
                            .ok_or(CalcError::Overflow)?;
                        i += 1;
                    }
                    None => break,
                }
            }
            tokens.push(Token::Number(normalize_literal(value, width, signed)));
            continue;
        }

        let token = match c {
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' | '×' => Token::Mul,
            '/' | '÷' => Token::Div,
            '%' => Token::Mod,
            '&' => Token::And,
            '|' => Token::Or,
            '^' => Token::Xor,
            '~' => Token::Not,
            '<' if chars.get(i + 1) == Some(&'<') => {
                i += 1;
                Token::Shl
            }
            '>' if chars.get(i + 1) == Some(&'>') => {
                i += 1;
                Token::Shr
            }
            '(' => Token::LParen,
            ')' => Token::RParen,
            other => return Err(CalcError::InvalidCharacter(other)),
        };
        tokens.push(token);
        i += 1;
    }
    Ok(tokens)
}

fn normalize_literal(value: u128, width: BitWidth, signed: bool) -> i128 {
    let masked = value & width.mask();
    if signed && masked & (1_u128 << (width.bits() - 1)) != 0 {
        (masked as i128) - (1_i128 << width.bits())
    } else {
        masked as i128
    }
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
    width: BitWidth,
    signed: bool,
}

impl Parser {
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

    fn normalize(&self, value: i128) -> i128 {
        let normalized = self.width.normalize(value);
        if self.signed {
            normalized
        } else {
            (normalized as u128 & self.width.mask()) as i128
        }
    }

    fn expression(&mut self) -> IntResult<i128> {
        let mut left = self.bit_or()?;
        loop {
            let operator = match self.peek() {
                Some(Token::Plus) => '+',
                Some(Token::Minus) => '-',
                _ => break,
            };
            self.advance();
            let right = self.bit_or()?;
            let result = match operator {
                '+' => left.wrapping_add(right),
                _ => left.wrapping_sub(right),
            };
            left = self.normalize(result);
        }
        Ok(left)
    }

    fn bit_or(&mut self) -> IntResult<i128> {
        let mut left = self.bit_xor()?;
        while matches!(self.peek(), Some(Token::Or)) {
            self.advance();
            let right = self.bit_xor()?;
            left = self.normalize(left | right);
        }
        Ok(left)
    }

    fn bit_xor(&mut self) -> IntResult<i128> {
        let mut left = self.bit_and()?;
        while matches!(self.peek(), Some(Token::Xor)) {
            self.advance();
            let right = self.bit_and()?;
            left = self.normalize(left ^ right);
        }
        Ok(left)
    }

    fn bit_and(&mut self) -> IntResult<i128> {
        let mut left = self.shift()?;
        while matches!(self.peek(), Some(Token::And)) {
            self.advance();
            let right = self.shift()?;
            left = self.normalize(left & right);
        }
        Ok(left)
    }

    fn shift(&mut self) -> IntResult<i128> {
        let mut left = self.term()?;
        loop {
            let operator = self.peek().cloned();
            let right_shift = match operator {
                Some(Token::Shl) => false,
                Some(Token::Shr) => true,
                _ => break,
            };
            self.advance();
            let amount = self.term()?;
            if amount < 0 || amount > self.width.bits() as i128 {
                return Err(CalcError::InvalidArgument(
                    "shift amount out of range".to_owned(),
                ));
            }
            let result = if right_shift {
                left.wrapping_shr(amount as u32)
            } else {
                left.wrapping_shl(amount as u32)
            };
            left = self.normalize(result);
        }
        Ok(left)
    }

    fn term(&mut self) -> IntResult<i128> {
        let mut left = self.unary()?;
        loop {
            let operator = match self.peek() {
                Some(Token::Mul) => '*',
                Some(Token::Div) => '/',
                Some(Token::Mod) => '%',
                _ => break,
            };
            self.advance();
            let right = self.unary()?;
            let result = match operator {
                '*' => left.wrapping_mul(right),
                '/' => {
                    if right == 0 {
                        return Err(CalcError::DivisionByZero);
                    }
                    left.wrapping_div(right)
                }
                _ => {
                    if right == 0 {
                        return Err(CalcError::DivisionByZero);
                    }
                    left.wrapping_rem(right)
                }
            };
            left = self.normalize(result);
        }
        Ok(left)
    }

    fn unary(&mut self) -> IntResult<i128> {
        match self.peek() {
            Some(Token::Minus) => {
                self.advance();
                let value = self.unary()?;
                Ok(self.normalize(value.wrapping_neg()))
            }
            Some(Token::Plus) => {
                self.advance();
                self.unary()
            }
            Some(Token::Not) => {
                self.advance();
                let value = self.unary()?;
                Ok(self.normalize(!value))
            }
            _ => self.primary(),
        }
    }

    fn primary(&mut self) -> IntResult<i128> {
        match self.advance() {
            Some(Token::Number(value)) => Ok(value),
            Some(Token::LParen) => {
                let value = self.expression()?;
                if !matches!(self.peek(), Some(Token::RParen)) {
                    return Err(CalcError::UnbalancedParentheses);
                }
                self.advance();
                Ok(value)
            }
            Some(Token::RParen) => Err(CalcError::UnexpectedToken(")".to_owned())),
            Some(_) => Err(CalcError::MissingOperand),
            None => Err(CalcError::EmptyExpression),
        }
    }
}

/// Evaluates an integer expression to a bit pattern masked to `width`.
pub fn evaluate(input: &str, base: Base, width: BitWidth, signed: bool) -> IntResult<u128> {
    if input.trim().is_empty() {
        return Err(CalcError::EmptyExpression);
    }
    let tokens = tokenize(input, base, width, signed)?;
    let mut parser = Parser {
        tokens,
        position: 0,
        width,
        signed,
    };
    let value = parser.expression()?;
    if parser.peek().is_some() {
        return Err(CalcError::UnexpectedToken(
            parser.tokens[parser.position].describe(),
        ));
    }
    Ok(value as u128 & width.mask())
}

impl Token {
    fn describe(&self) -> String {
        match self {
            Self::Number(value) => value.to_string(),
            Self::Plus => "+".to_owned(),
            Self::Minus => "-".to_owned(),
            Self::Mul => "*".to_owned(),
            Self::Div => "/".to_owned(),
            Self::Mod => "%".to_owned(),
            Self::And => "&".to_owned(),
            Self::Or => "|".to_owned(),
            Self::Xor => "^".to_owned(),
            Self::Not => "~".to_owned(),
            Self::Shl => "<<".to_owned(),
            Self::Shr => ">>".to_owned(),
            Self::LParen => "(".to_owned(),
            Self::RParen => ")".to_owned(),
        }
    }
}

fn format_unsigned(mut value: u128, base: Base, group: bool) -> String {
    if value == 0 {
        return "0".to_owned();
    }
    let radix = base.radix();
    let mut digits = Vec::new();
    while value > 0 {
        let digit = (value % radix as u128) as u8;
        digits.push(
            char::from_digit(digit as u32, radix)
                .unwrap()
                .to_ascii_uppercase(),
        );
        value /= radix as u128;
    }
    digits.reverse();
    let group_size = match base {
        Base::Binary | Base::Hexadecimal => 4,
        _ => 3,
    };
    let separator = if base == Base::Decimal { ',' } else { ' ' };
    let mut result = String::new();
    for (index, digit) in digits.iter().enumerate() {
        if group && index > 0 && (digits.len() - index) % group_size == 0 {
            result.push(separator);
        }
        result.push(*digit);
    }
    result
}

/// Formats a masked bit pattern in the requested base.
pub fn format_value(value: u128, base: Base, width: BitWidth, signed: bool, group: bool) -> String {
    let bits = value & width.mask();
    if signed && bits & (1_u128 << (width.bits() - 1)) != 0 {
        let magnitude = ((!bits) & width.mask()) + 1;
        format!("-{}", format_unsigned(magnitude, base, group))
    } else {
        format_unsigned(bits, base, group)
    }
}

/// Converts a decimal value into the programmer display without losing the
/// bit pattern (used when reusing a standard-mode result).
pub fn from_decimal(value: Decimal, width: BitWidth) -> IntResult<u128> {
    let integer = value.trunc().to_i128().ok_or(CalcError::InvalidArgument(
        "value is outside integer range".to_owned(),
    ))?;
    Ok(integer as u128 & width.mask())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::dec;

    fn eval(input: &str) -> u128 {
        evaluate(input, Base::Decimal, BitWidth::Bits64, false).unwrap()
    }

    #[test]
    fn precedence_matches_programmer_expectations() {
        assert_eq!(eval("1 + 2 * 3"), 7);
        assert_eq!(eval("(1 + 2) * 3"), 9);
        // & binds tighter than ^, which binds tighter than |
        assert_eq!(eval("15 & 7 ^ 1 | 8"), 14);
    }

    #[test]
    fn bases_and_operators() {
        assert_eq!(
            evaluate("FF + 1", Base::Hexadecimal, BitWidth::Bits64, false).unwrap(),
            256
        );
        assert_eq!(
            evaluate("1010 + 0011", Base::Binary, BitWidth::Bits64, false).unwrap(),
            13
        );
        assert_eq!(
            evaluate("0x1F & 0x0F", Base::Decimal, BitWidth::Bits64, false).unwrap(),
            15
        );
        assert_eq!(eval("1 << 4"), 16);
        assert_eq!(eval("256 >> 4"), 16);
        assert_eq!(eval("~0 & 15"), 15);
    }

    #[test]
    fn word_sizes_wrap() {
        assert_eq!(
            evaluate("255 + 1", Base::Decimal, BitWidth::Bits8, false).unwrap(),
            0
        );
        assert_eq!(
            evaluate("~0", Base::Decimal, BitWidth::Bits8, false).unwrap(),
            255
        );
    }

    #[test]
    fn signed_display_uses_twos_complement() {
        let bits = evaluate("-1", Base::Decimal, BitWidth::Bits8, true).unwrap();
        assert_eq!(
            format_value(bits, Base::Decimal, BitWidth::Bits8, true, false),
            "-1"
        );
        assert_eq!(
            format_value(bits, Base::Hexadecimal, BitWidth::Bits8, true, false),
            "-1"
        );
        assert_eq!(
            format_value(bits, Base::Decimal, BitWidth::Bits8, false, false),
            "255"
        );
    }

    #[test]
    fn errors_are_graceful() {
        assert!(matches!(
            evaluate("1 / 0", Base::Decimal, BitWidth::Bits64, false),
            Err(CalcError::DivisionByZero)
        ));
        assert!(matches!(
            evaluate("2", Base::Binary, BitWidth::Bits64, false).map_err(|_| ()),
            Err(())
        ));
        assert!(matches!(
            evaluate("", Base::Decimal, BitWidth::Bits64, false),
            Err(CalcError::EmptyExpression)
        ));
    }

    #[test]
    fn formatting_groups_by_base() {
        assert_eq!(
            format_value(
                0xDEAD_BEEF,
                Base::Hexadecimal,
                BitWidth::Bits64,
                false,
                true
            ),
            "DEAD BEEF"
        );
        assert_eq!(
            format_value(1_234_567, Base::Decimal, BitWidth::Bits64, false, true),
            "1,234,567"
        );
        assert_eq!(
            format_value(0b1010_1010, Base::Binary, BitWidth::Bits8, false, true),
            "1010 1010"
        );
    }

    #[test]
    fn decimal_to_bits() {
        assert_eq!(from_decimal(dec!(-1), BitWidth::Bits8).unwrap(), 255);
    }
}
