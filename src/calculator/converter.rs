//! Offline unit conversions. All data is compiled into the binary.

use std::fmt;

use super::engine::CalcError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Category {
    Length,
    Area,
    Volume,
    Weight,
    Temperature,
    Speed,
    Time,
    Energy,
    Pressure,
    DigitalStorage,
    Angle,
}

impl fmt::Display for Category {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

impl Category {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Length => "Length",
            Self::Area => "Area",
            Self::Volume => "Volume",
            Self::Weight => "Weight & mass",
            Self::Temperature => "Temperature",
            Self::Speed => "Speed",
            Self::Time => "Time",
            Self::Energy => "Energy",
            Self::Pressure => "Pressure",
            Self::DigitalStorage => "Digital storage",
            Self::Angle => "Angles",
        }
    }

    pub const fn all() -> &'static [Self] {
        &[
            Self::Length,
            Self::Area,
            Self::Volume,
            Self::Weight,
            Self::Temperature,
            Self::Speed,
            Self::Time,
            Self::Energy,
            Self::Pressure,
            Self::DigitalStorage,
            Self::Angle,
        ]
    }
}

/// `base = (value + offset) * factor`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Unit {
    pub id: &'static str,
    pub name: &'static str,
    pub symbol: &'static str,
    pub factor: f64,
    pub offset: f64,
}

impl fmt::Display for Unit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} ({})", self.name, self.symbol)
    }
}

impl Unit {
    const fn new(id: &'static str, name: &'static str, symbol: &'static str, factor: f64) -> Self {
        Self {
            id,
            name,
            symbol,
            factor,
            offset: 0.0,
        }
    }

    const fn shifted(
        id: &'static str,
        name: &'static str,
        symbol: &'static str,
        factor: f64,
        offset: f64,
    ) -> Self {
        Self {
            id,
            name,
            symbol,
            factor,
            offset,
        }
    }
}

const LENGTH_UNITS: &[Unit] = &[
    Unit::new("km", "Kilometre", "km", 1_000.0),
    Unit::new("m", "Metre", "m", 1.0),
    Unit::new("cm", "Centimetre", "cm", 0.01),
    Unit::new("mm", "Millimetre", "mm", 0.001),
    Unit::new("mi", "Mile", "mi", 1_609.344),
    Unit::new("yd", "Yard", "yd", 0.9144),
    Unit::new("ft", "Foot", "ft", 0.3048),
    Unit::new("in", "Inch", "in", 0.0254),
    Unit::new("nmi", "Nautical mile", "nmi", 1_852.0),
];

const AREA_UNITS: &[Unit] = &[
    Unit::new("km2", "Square kilometre", "km²", 1.0e6),
    Unit::new("m2", "Square metre", "m²", 1.0),
    Unit::new("cm2", "Square centimetre", "cm²", 1.0e-4),
    Unit::new("ha", "Hectare", "ha", 1.0e4),
    Unit::new("acre", "Acre", "ac", 4_046.856_422_4),
    Unit::new("mi2", "Square mile", "mi²", 2_589_988.110_336),
    Unit::new("ft2", "Square foot", "ft²", 0.092_903_04),
    Unit::new("in2", "Square inch", "in²", 0.000_645_16),
];

const VOLUME_UNITS: &[Unit] = &[
    Unit::new("l", "Litre", "L", 1.0),
    Unit::new("ml", "Millilitre", "mL", 0.001),
    Unit::new("m3", "Cubic metre", "m³", 1_000.0),
    Unit::new("cm3", "Cubic centimetre", "cm³", 0.001),
    Unit::new("gal", "US gallon", "gal", 3.785_411_784),
    Unit::new("qt", "US quart", "qt", 0.946_352_946),
    Unit::new("pt", "US pint", "pt", 0.473_176_473),
    Unit::new("cup", "US cup", "cup", 0.236_588_236_5),
    Unit::new("tbsp", "Tablespoon", "tbsp", 0.014_786_764_781_25),
    Unit::new("tsp", "Teaspoon", "tsp", 0.004_928_921_593_75),
    Unit::new("floz", "US fluid ounce", "fl oz", 0.029_573_529_562_5),
    Unit::new("impgal", "Imperial gallon", "gal (UK)", 4.546_09),
];

const WEIGHT_UNITS: &[Unit] = &[
    Unit::new("kg", "Kilogram", "kg", 1.0),
    Unit::new("g", "Gram", "g", 0.001),
    Unit::new("mg", "Milligram", "mg", 1.0e-6),
    Unit::new("t", "Metric tonne", "t", 1_000.0),
    Unit::new("lb", "Pound", "lb", 0.453_592_37),
    Unit::new("oz", "Ounce", "oz", 0.028_349_523_125),
    Unit::new("st", "Stone", "st", 6.350_293_18),
    Unit::new("gr", "Grain", "gr", 0.000_064_798_91),
];

const TEMPERATURE_UNITS: &[Unit] = &[
    Unit::shifted("k", "Kelvin", "K", 1.0, 0.0),
    Unit::shifted("c", "Celsius", "°C", 1.0, 273.15),
    Unit::shifted("f", "Fahrenheit", "°F", 5.0 / 9.0, 459.67),
];

const SPEED_UNITS: &[Unit] = &[
    Unit::new("mps", "Metre per second", "m/s", 1.0),
    Unit::new("kph", "Kilometre per hour", "km/h", 1.0 / 3.6),
    Unit::new("mph", "Mile per hour", "mph", 0.447_04),
    Unit::new("fps", "Foot per second", "ft/s", 0.3048),
    Unit::new("knot", "Knot", "kn", 1_852.0 / 3_600.0),
    Unit::new("mach", "Mach (approximate)", "Ma", 343.0),
];

const TIME_UNITS: &[Unit] = &[
    Unit::new("s", "Second", "s", 1.0),
    Unit::new("ms", "Millisecond", "ms", 0.001),
    Unit::new("us", "Microsecond", "µs", 1.0e-6),
    Unit::new("min", "Minute", "min", 60.0),
    Unit::new("h", "Hour", "h", 3_600.0),
    Unit::new("day", "Day", "d", 86_400.0),
    Unit::new("week", "Week", "wk", 604_800.0),
    Unit::new("month", "Month (average)", "mo", 2_629_746.0),
    Unit::new("year", "Year (average)", "yr", 31_556_952.0),
];

const ENERGY_UNITS: &[Unit] = &[
    Unit::new("j", "Joule", "J", 1.0),
    Unit::new("kj", "Kilojoule", "kJ", 1_000.0),
    Unit::new("cal", "Calorie", "cal", 4.184),
    Unit::new("kcal", "Kilocalorie", "kcal", 4_184.0),
    Unit::new("wh", "Watt hour", "Wh", 3_600.0),
    Unit::new("kwh", "Kilowatt hour", "kWh", 3.6e6),
    Unit::new("btu", "British thermal unit", "BTU", 1_055.055_852_62),
    Unit::new("ev", "Electronvolt", "eV", 1.602_176_634e-19),
];

const PRESSURE_UNITS: &[Unit] = &[
    Unit::new("pa", "Pascal", "Pa", 1.0),
    Unit::new("kpa", "Kilopascal", "kPa", 1_000.0),
    Unit::new("mpa", "Megapascal", "MPa", 1.0e6),
    Unit::new("bar", "Bar", "bar", 1.0e5),
    Unit::new("mbar", "Millibar", "mbar", 100.0),
    Unit::new("atm", "Atmosphere", "atm", 101_325.0),
    Unit::new("psi", "Pound per square inch", "psi", 6_894.757_293_168),
    Unit::new("mmhg", "Millimetre of mercury", "mmHg", 133.322_387_415),
];

const DIGITAL_STORAGE_UNITS: &[Unit] = &[
    Unit::new("b", "Bit", "bit", 0.125),
    Unit::new("byte", "Byte", "B", 1.0),
    Unit::new("kb", "Kilobyte", "KB", 1.0e3),
    Unit::new("mb", "Megabyte", "MB", 1.0e6),
    Unit::new("gb", "Gigabyte", "GB", 1.0e9),
    Unit::new("tb", "Terabyte", "TB", 1.0e12),
    Unit::new("kib", "Kibibyte", "KiB", 1_024.0),
    Unit::new("mib", "Mebibyte", "MiB", 1_048_576.0),
    Unit::new("gib", "Gibibyte", "GiB", 1_073_741_824.0),
    Unit::new("tib", "Tebibyte", "TiB", 1_099_511_627_776.0),
];

const ANGLE_UNITS: &[Unit] = &[
    Unit::new("rad", "Radian", "rad", 1.0),
    Unit::new("deg", "Degree", "°", std::f64::consts::PI / 180.0),
    Unit::new("grad", "Gradian", "gon", std::f64::consts::PI / 200.0),
    Unit::new("turn", "Turn", "turn", std::f64::consts::TAU),
    Unit::new("arcmin", "Arcminute", "′", std::f64::consts::PI / 10_800.0),
    Unit::new("arcsec", "Arcsecond", "″", std::f64::consts::PI / 648_000.0),
];

pub const fn units(category: Category) -> &'static [Unit] {
    match category {
        Category::Length => LENGTH_UNITS,
        Category::Area => AREA_UNITS,
        Category::Volume => VOLUME_UNITS,
        Category::Weight => WEIGHT_UNITS,
        Category::Temperature => TEMPERATURE_UNITS,
        Category::Speed => SPEED_UNITS,
        Category::Time => TIME_UNITS,
        Category::Energy => ENERGY_UNITS,
        Category::Pressure => PRESSURE_UNITS,
        Category::DigitalStorage => DIGITAL_STORAGE_UNITS,
        Category::Angle => ANGLE_UNITS,
    }
}

pub fn find_unit(category: Category, id: &str) -> Option<&'static Unit> {
    units(category).iter().find(|unit| unit.id == id)
}

pub fn convert(value: f64, from: &Unit, to: &Unit) -> Result<f64, CalcError> {
    if !value.is_finite() {
        return Err(CalcError::InvalidArgument(
            "value must be finite".to_owned(),
        ));
    }
    let base = (value + from.offset) * from.factor;
    let result = base / to.factor - to.offset;
    if !result.is_finite() {
        return Err(CalcError::Overflow);
    }
    Ok(result)
}

/// Formats a conversion result without forcing scientific notation for
/// ordinary values.
pub fn format_result(value: f64, precision: u32, decimal_separator: char) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    let magnitude = value.abs();
    if !(1.0e-6..1.0e12).contains(&magnitude) {
        let exponent = magnitude.log10().floor() as i32;
        let mantissa = value / 10_f64.powi(exponent);
        let mut digits = format!("{:.*}", precision as usize, mantissa);
        if let Some(dot) = digits.find('.') {
            let trimmed = digits[dot..].trim_end_matches('0').trim_end_matches('.');
            digits.truncate(dot + trimmed.len());
        }
        format!(
            "{}e{exponent:+}",
            digits.replace('.', &decimal_separator.to_string())
        )
    } else {
        let mut digits = format!("{:.*}", precision as usize, value);
        if let Some(dot) = digits.find('.') {
            let trimmed = digits[dot..].trim_end_matches('0').trim_end_matches('.');
            if trimmed.is_empty() {
                digits.truncate(dot);
            } else {
                digits.truncate(dot + trimmed.len());
            }
        }
        digits.replace('.', &decimal_separator.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn converted(value: f64, category: Category, from: &str, to: &str) -> f64 {
        let from_unit = find_unit(category, from).unwrap();
        let to_unit = find_unit(category, to).unwrap();
        convert(value, from_unit, to_unit).unwrap()
    }

    #[test]
    fn length_and_area() {
        assert!((converted(1.0, Category::Length, "km", "mi") - 0.621_371_192_2).abs() < 1e-9);
        assert!((converted(1.0, Category::Length, "in", "cm") - 2.54).abs() < 1e-9);
        assert!((converted(1.0, Category::Area, "acre", "m2") - 4_046.856_422_4).abs() < 1e-6);
    }

    #[test]
    fn temperature_offsets() {
        assert!((converted(100.0, Category::Temperature, "c", "f") - 212.0).abs() < 1e-9);
        assert!((converted(0.0, Category::Temperature, "c", "k") - 273.15).abs() < 1e-9);
        assert!((converted(-40.0, Category::Temperature, "f", "c") + 40.0).abs() < 1e-9);
    }

    #[test]
    fn storage_and_angles() {
        assert!(
            (converted(1.0, Category::DigitalStorage, "gib", "byte") - 1_073_741_824.0).abs() < 1.0
        );
        assert!(
            (converted(90.0, Category::Angle, "deg", "rad") - std::f64::consts::FRAC_PI_2).abs()
                < 1e-12
        );
    }

    #[test]
    fn other_categories_are_symmetric() {
        for category in Category::all() {
            for unit in units(*category) {
                let back = converted(
                    converted(42.0, *category, unit.id, unit.id),
                    *category,
                    unit.id,
                    unit.id,
                );
                assert!(
                    (back - 42.0).abs() < 1e-6,
                    "{} / {}",
                    category.label(),
                    unit.id
                );
            }
        }
    }

    #[test]
    fn formatting() {
        assert_eq!(format_result(1_234.5, 2, '.'), "1234.5");
        assert_eq!(format_result(1_234.5, 2, ','), "1234,5");
        assert!(format_result(1.0e14, 3, '.').contains('e'));
    }
}
