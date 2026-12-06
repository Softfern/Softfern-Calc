//! Scientific functions and angle handling.
//!
//! Transcendental functions are evaluated with `f64` and the result is
//! converted back to `Decimal`. This is documented as a precision limitation:
//! about 15 significant decimal digits are available for these functions,
//! while basic arithmetic keeps the full 28-digit `Decimal` precision.

use std::fmt;

use rust_decimal::Decimal;
use rust_decimal::prelude::*;

use super::engine::{CalcError, CalcResult};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AngleMode {
    #[default]
    Degrees,
    Radians,
}

impl fmt::Display for AngleMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

impl AngleMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Degrees => "DEG",
            Self::Radians => "RAD",
        }
    }

    pub const fn all() -> &'static [Self] {
        &[Self::Degrees, Self::Radians]
    }

    fn to_radians(self, value: f64) -> f64 {
        match self {
            Self::Degrees => value.to_radians(),
            Self::Radians => value,
        }
    }

    fn to_angle(self, radians: f64) -> f64 {
        match self {
            Self::Degrees => radians.to_degrees(),
            Self::Radians => radians,
        }
    }
}

/// Functions understood by the expression engine. Names are lowercase.
pub fn is_function(name: &str) -> bool {
    matches!(
        name,
        "sqrt"
            | "abs"
            | "ln"
            | "log"
            | "log10"
            | "log2"
            | "sin"
            | "cos"
            | "tan"
            | "asin"
            | "acos"
            | "atan"
            | "sinh"
            | "cosh"
            | "tanh"
            | "exp"
            | "floor"
            | "ceil"
            | "round"
            | "sign"
            | "recip"
    )
}

/// Number of arguments a function accepts. `log` accepts one or two.
pub fn arity(name: &str) -> &'static [usize] {
    match name {
        "log" => &[1, 2],
        _ => &[1],
    }
}

pub fn eval_function(name: &str, args: &[Decimal], angle: AngleMode) -> CalcResult<Decimal> {
    if !is_function(name) {
        return Err(CalcError::UnknownFunction(name.to_owned()));
    }
    if !arity(name).contains(&args.len()) {
        return Err(CalcError::InvalidArgument(format!(
            "{name} expects {} argument(s)",
            arity(name)[0]
        )));
    }

    let value = args[0]
        .to_f64()
        .ok_or_else(|| CalcError::InvalidArgument("value out of range".to_owned()))?;

    let result = match name {
        "sqrt" => {
            if value < 0.0 {
                return Err(CalcError::Domain(
                    "square root of a negative number".to_owned(),
                ));
            }
            value.sqrt()
        }
        "abs" => value.abs(),
        "ln" => {
            if value <= 0.0 {
                return Err(CalcError::Domain("ln is only defined for x > 0".to_owned()));
            }
            value.ln()
        }
        "log10" => {
            if value <= 0.0 {
                return Err(CalcError::Domain(
                    "log is only defined for x > 0".to_owned(),
                ));
            }
            value.log10()
        }
        "log2" => {
            if value <= 0.0 {
                return Err(CalcError::Domain(
                    "log is only defined for x > 0".to_owned(),
                ));
            }
            value.log2()
        }
        "log" => {
            if value <= 0.0 {
                return Err(CalcError::Domain(
                    "log is only defined for x > 0".to_owned(),
                ));
            }
            if args.len() == 2 {
                let base = args[1].to_f64().ok_or(CalcError::Overflow)?;
                if base <= 0.0 || (base - 1.0).abs() < f64::EPSILON {
                    return Err(CalcError::Domain(
                        "log base must be positive and not 1".to_owned(),
                    ));
                }
                value.log(base)
            } else {
                value.log10()
            }
        }
        "sin" => angle.to_radians(value).sin(),
        "cos" => angle.to_radians(value).cos(),
        "tan" => {
            let radians = angle.to_radians(value);
            // Reject exact poles (90°, 270°, ...) instead of returning a huge
            // but meaningless floating point approximation.
            let pole = match angle {
                AngleMode::Degrees => (value - 90.0).rem_euclid(180.0).abs() < 1e-12,
                AngleMode::Radians => radians.cos().abs() < 1e-14,
            };
            if pole {
                return Err(CalcError::Domain(
                    "tangent is undefined at this angle".to_owned(),
                ));
            }
            radians.tan()
        }
        "asin" | "acos" => {
            if !(-1.0..=1.0).contains(&value) {
                return Err(CalcError::Domain(
                    "inverse trigonometric functions need a value in [-1, 1]".to_owned(),
                ));
            }
            if name == "asin" {
                angle.to_angle(value.asin())
            } else {
                angle.to_angle(value.acos())
            }
        }
        "atan" => angle.to_angle(value.atan()),
        "sinh" => value.sinh(),
        "cosh" => value.cosh(),
        "tanh" => value.tanh(),
        "exp" => value.exp(),
        "floor" => value.floor(),
        "ceil" => value.ceil(),
        "round" => value.round(),
        "sign" => {
            if value > 0.0 {
                1.0
            } else if value < 0.0 {
                -1.0
            } else {
                0.0
            }
        }
        "recip" => {
            if value == 0.0 {
                return Err(CalcError::DivisionByZero);
            }
            1.0 / value
        }
        _ => return Err(CalcError::UnknownFunction(name.to_owned())),
    };

    if !result.is_finite() {
        return Err(CalcError::Overflow);
    }
    Decimal::from_f64(result).ok_or(CalcError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::dec;

    #[test]
    fn degree_and_radian_sine() {
        let deg = eval_function("sin", &[dec!(30)], AngleMode::Degrees).unwrap();
        let rad = eval_function(
            "sin",
            &[Decimal::from_f64(std::f64::consts::FRAC_PI_6).unwrap()],
            AngleMode::Radians,
        )
        .unwrap();
        assert!((deg.to_f64().unwrap() - 0.5).abs() < 1e-10);
        assert!((rad.to_f64().unwrap() - 0.5).abs() < 1e-10);
    }

    #[test]
    fn invalid_domains_are_reported() {
        assert!(matches!(
            eval_function("sqrt", &[dec!(-1)], AngleMode::Radians),
            Err(CalcError::Domain(_))
        ));
        assert!(matches!(
            eval_function("ln", &[dec!(0)], AngleMode::Radians),
            Err(CalcError::Domain(_))
        ));
        assert!(matches!(
            eval_function("asin", &[dec!(2)], AngleMode::Radians),
            Err(CalcError::Domain(_))
        ));
        assert!(matches!(
            eval_function("tan", &[dec!(90)], AngleMode::Degrees),
            Err(CalcError::Domain(_))
        ));
    }
}
