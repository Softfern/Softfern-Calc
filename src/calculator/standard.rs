//! Standard calculator helpers: display formatting and single-value operations.

use std::fmt;

use rust_decimal::prelude::*;
use rust_decimal::{Decimal, RoundingStrategy};

use super::engine::{CalcError, CalcResult, EvalContext};
use super::scientific;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ScientificNotation {
    #[default]
    Auto,
    Always,
    Never,
}

impl fmt::Display for ScientificNotation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

impl ScientificNotation {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Always => "Always",
            Self::Never => "Never",
        }
    }

    pub const fn all() -> &'static [Self] {
        &[Self::Auto, Self::Always, Self::Never]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOperation {
    Square,
    Reciprocal,
    SquareRoot,
    Negate,
    Factorial,
    Absolute,
}

impl UnaryOperation {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Square => "x²",
            Self::Reciprocal => "1/x",
            Self::SquareRoot => "sqrt",
            Self::Negate => "±",
            Self::Factorial => "n!",
            Self::Absolute => "abs",
        }
    }

    pub fn apply(self, value: Decimal, context: &EvalContext) -> CalcResult<Decimal> {
        match self {
            Self::Square => value.checked_mul(value).ok_or(CalcError::Overflow),
            Self::Reciprocal => {
                if value.is_zero() {
                    Err(CalcError::DivisionByZero)
                } else {
                    Decimal::ONE.checked_div(value).ok_or(CalcError::Overflow)
                }
            }
            Self::SquareRoot => scientific::eval_function("sqrt", &[value], context.angle),
            Self::Absolute => scientific::eval_function("abs", &[value], context.angle),
            Self::Negate => value
                .checked_mul(Decimal::NEGATIVE_ONE)
                .ok_or(CalcError::Overflow),
            Self::Factorial => {
                let expression = format!("{}!", value);
                super::engine::evaluate(&expression, context)
            }
        }
    }
}

/// Formats a result according to the user's display preferences.
pub fn format_value(
    value: Decimal,
    precision: u32,
    grouping: bool,
    decimal_separator: char,
    notation: ScientificNotation,
) -> String {
    if value.is_zero() {
        return "0".to_owned();
    }

    let magnitude = value.abs();
    let scientific = match notation {
        ScientificNotation::Always => true,
        ScientificNotation::Never => false,
        ScientificNotation::Auto => {
            magnitude < Decimal::new(1, 6) || magnitude >= Decimal::from(1_000_000_000_000_i64)
        }
    };

    if scientific {
        return format_scientific(value, precision, decimal_separator);
    }

    let rounded = if precision <= 28 {
        value.round_dp_with_strategy(precision, RoundingStrategy::MidpointAwayFromZero)
    } else {
        value
    };
    let mut text = rounded.normalize().to_string();
    if text.contains(['e', 'E']) {
        return format_scientific(value, precision, decimal_separator);
    }
    if let Some(dot) = text.find('.') {
        let trimmed = text[dot..].trim_end_matches('0').trim_end_matches('.');
        if trimmed.is_empty() {
            text.truncate(dot);
        } else if trimmed.len() < text.len() - dot {
            text.truncate(dot + trimmed.len());
        }
    }

    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", text.as_str()),
    };
    let (integer, fraction) = match digits.split_once('.') {
        Some((integer, fraction)) => (integer, Some(fraction)),
        None => (digits, None),
    };
    let grouped = if grouping {
        group_digits(integer, if decimal_separator == ',' { '.' } else { ',' })
    } else {
        integer.to_owned()
    };
    let mut result = format!("{sign}{grouped}");
    if let Some(fraction) = fraction {
        result.push(decimal_separator);
        result.push_str(fraction);
    }
    result
}

fn group_digits(digits: &str, separator: char) -> String {
    let mut result = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, character) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            result.push(separator);
        }
        result.push(character);
    }
    result
}

fn format_scientific(value: Decimal, precision: u32, decimal_separator: char) -> String {
    let Some(number) = value.to_f64() else {
        return value.to_string();
    };
    let exponent = if number == 0.0 {
        0
    } else {
        number.abs().log10().floor() as i32
    };
    let mantissa = number / 10_f64.powi(exponent);
    let mut text = format!("{:.*}", precision as usize, mantissa);
    if let Some(dot) = text.find('.') {
        let trimmed = text[dot..].trim_end_matches('0').trim_end_matches('.');
        if trimmed.is_empty() {
            text.truncate(dot);
        } else if trimmed.len() < text.len() - dot {
            text.truncate(dot + trimmed.len());
        }
    }
    text = text.replace('.', &decimal_separator.to_string());
    format!("{text}e{exponent:+}")
}

/// Toggles the sign of the last number in an expression, leaving earlier
/// operators and parentheses untouched.
pub fn toggle_last_sign(expression: &str) -> String {
    let text = expression.trim_end();
    let bytes = text.as_bytes();
    let mut start = text.len();
    while start > 0 && (bytes[start - 1].is_ascii_digit() || bytes[start - 1] == b'.') {
        start -= 1;
    }
    if start == text.len() {
        return format!("-{text}");
    }
    if start > 0 && matches!(bytes[start - 1], b'e' | b'E') {
        let exponent_start = start - 1;
        start = exponent_start;
        if start > 0 && matches!(bytes[start - 1], b'+' | b'-') {
            start -= 1;
        }
        while start > 0 && bytes[start - 1].is_ascii_digit() {
            start -= 1;
        }
    }
    let mut number_start = start;
    let mut sign_index = number_start;
    while sign_index > 0 && bytes[sign_index - 1].is_ascii_whitespace() {
        sign_index -= 1;
    }
    if sign_index > 0 && matches!(bytes[sign_index - 1], b'-' | b'+') {
        let mut operator_index = sign_index - 1;
        while operator_index > 0 && bytes[operator_index - 1].is_ascii_whitespace() {
            operator_index -= 1;
        }
        if operator_index == 0
            || matches!(
                bytes[operator_index - 1],
                b'+' | b'-' | b'*' | b'/' | b'(' | b'^'
            )
        {
            number_start = sign_index - 1;
        }
    }
    let (before, number) = text.split_at(number_start);
    if let Some(positive) = number.strip_prefix('-') {
        format!("{before}{positive}")
    } else if let Some(positive) = number.strip_prefix('+') {
        format!("{before}-{positive}")
    } else {
        format!("{before}-{number}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::dec;

    #[test]
    fn groups_and_separators() {
        assert_eq!(
            format_value(dec!(1234567.89), 2, true, '.', ScientificNotation::Never),
            "1,234,567.89"
        );
        assert_eq!(
            format_value(dec!(1234567.89), 2, false, '.', ScientificNotation::Never),
            "1234567.89"
        );
        assert_eq!(
            format_value(dec!(1234.5), 2, true, ',', ScientificNotation::Never),
            "1.234,5"
        );
        assert_eq!(
            format_value(dec!(0), 4, true, '.', ScientificNotation::Auto),
            "0"
        );
    }

    #[test]
    fn trims_unused_zeros() {
        assert_eq!(
            format_value(dec!(1.5000), 6, false, '.', ScientificNotation::Never),
            "1.5"
        );
        assert_eq!(
            format_value(dec!(2.000), 6, false, '.', ScientificNotation::Never),
            "2"
        );
    }

    #[test]
    fn scientific_notation() {
        let text = format_value(dec!(1230000), 3, false, '.', ScientificNotation::Always);
        assert_eq!(text, "1.23e+6");
        let small = format_value(dec!(0.000000123), 3, false, '.', ScientificNotation::Auto);
        assert_eq!(small, "1.23e-7");
    }

    #[test]
    fn sign_toggling() {
        assert_eq!(toggle_last_sign("12.5"), "-12.5");
        assert_eq!(toggle_last_sign("-12.5"), "12.5");
        assert_eq!(toggle_last_sign("3 + 4"), "3 + -4");
        assert_eq!(toggle_last_sign("3 * -4"), "3 * 4");
    }

    #[test]
    fn unary_operations() {
        let context = EvalContext::default();
        assert_eq!(
            UnaryOperation::Square.apply(dec!(5), &context).unwrap(),
            dec!(25)
        );
        assert_eq!(
            UnaryOperation::Reciprocal.apply(dec!(4), &context).unwrap(),
            dec!(0.25)
        );
        assert!(matches!(
            UnaryOperation::Reciprocal.apply(dec!(0), &context),
            Err(CalcError::DivisionByZero)
        ));
        assert_eq!(
            UnaryOperation::Factorial.apply(dec!(5), &context).unwrap(),
            dec!(120)
        );
    }
}
