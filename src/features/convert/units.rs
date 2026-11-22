//! The units that can be converted, grouped by what they measure.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Length,
    Mass,
    Temperature,
    Volume,
    Area,
    Speed,
    Data,
    Time,
}

#[derive(Debug, PartialEq)]
pub struct Unit {
    /// How the unit is written after a number.
    pub symbol: &'static str,
    pub kind: Kind,
    /// Size in the kind's base unit (meter, kilogram, kelvin, liter, m², m/s, byte, second).
    factor: f64,
    /// Added before scaling to the base unit; only temperatures have one.
    offset: f64,
    /// The unit converted to when no target is typed ("10 km" gives miles).
    pub default_to: &'static str,
    /// Lowercase spellings that name it, the symbol included.
    names: &'static [&'static str],
}

const fn unit(symbol: &'static str, kind: Kind, factor: f64, default_to: &'static str, names: &'static [&'static str]) -> Unit {
    Unit { symbol, kind, factor, offset: 0.0, default_to, names }
}

use Kind::*;

const UNITS: &[Unit] = &[
    unit("mm", Length, 0.001, "in", &["mm", "millimeter", "millimeters", "millimetre", "millimetres", "millimètre", "millimètres"]),
    unit("cm", Length, 0.01, "in", &["cm", "centimeter", "centimeters", "centimetre", "centimetres", "centimètre", "centimètres"]),
    unit("m", Length, 1.0, "ft", &["m", "meter", "meters", "metre", "metres", "mètre", "mètres"]),
    unit("km", Length, 1000.0, "mi", &["km", "kilometer", "kilometers", "kilometre", "kilometres", "kilomètre", "kilomètres"]),
    unit("in", Length, 0.0254, "cm", &["in", "inch", "inches", "pouce", "pouces", "\""]),
    unit("ft", Length, 0.3048, "m", &["ft", "foot", "feet", "pied", "pieds", "'"]),
    unit("yd", Length, 0.9144, "m", &["yd", "yard", "yards"]),
    unit("mi", Length, 1609.344, "km", &["mi", "mile", "miles"]),
    unit("mg", Mass, 1e-6, "g", &["mg", "milligram", "milligrams", "milligramme", "milligrammes"]),
    unit("g", Mass, 0.001, "oz", &["g", "gram", "grams", "gramme", "grammes"]),
    unit("kg", Mass, 1.0, "lb", &["kg", "kilo", "kilos", "kilogram", "kilograms", "kilogramme", "kilogrammes"]),
    unit("t", Mass, 1000.0, "lb", &["t", "tonne", "tonnes"]),
    unit("oz", Mass, 0.028349523125, "g", &["oz", "ounce", "ounces", "once", "onces"]),
    unit("lb", Mass, 0.45359237, "kg", &["lb", "lbs", "pound", "pounds", "livre", "livres"]),
    unit("st", Mass, 6.35029318, "kg", &["st", "stone", "stones"]),
    Unit { offset: 273.15, ..unit("°C", Temperature, 1.0, "°F", &["c", "°c", "ºc", "degc", "celsius"]) },
    Unit { offset: 459.67, ..unit("°F", Temperature, 5.0 / 9.0, "°C", &["f", "°f", "ºf", "degf", "fahrenheit"]) },
    unit("K", Temperature, 1.0, "°C", &["k", "kelvin", "kelvins"]),
    unit("ml", Volume, 0.001, "fl oz", &["ml", "milliliter", "milliliters", "millilitre", "millilitres"]),
    unit("cl", Volume, 0.01, "ml", &["cl", "centiliter", "centiliters", "centilitre", "centilitres"]),
    unit("l", Volume, 1.0, "gal", &["l", "liter", "liters", "litre", "litres"]),
    unit("m³", Volume, 1000.0, "l", &["m3", "m³"]),
    unit("gal", Volume, 3.785411784, "l", &["gal", "gallon", "gallons"]),
    unit("qt", Volume, 0.946352946, "l", &["qt", "quart", "quarts"]),
    unit("pt", Volume, 0.473176473, "ml", &["pt", "pint", "pints"]),
    unit("cup", Volume, 0.2365882365, "ml", &["cup", "cups"]),
    unit("fl oz", Volume, 0.0295735295625, "ml", &["fl oz", "floz", "fl. oz"]),
    unit("tbsp", Volume, 0.01478676478125, "ml", &["tbsp", "tablespoon", "tablespoons"]),
    unit("tsp", Volume, 0.00492892159375, "ml", &["tsp", "teaspoon", "teaspoons"]),
    unit("m²", Area, 1.0, "ft²", &["m2", "m²", "sqm"]),
    unit("km²", Area, 1e6, "mi²", &["km2", "km²"]),
    unit("ha", Area, 1e4, "acres", &["ha", "hectare", "hectares"]),
    unit("acres", Area, 4046.8564224, "ha", &["acre", "acres", "ac"]),
    unit("ft²", Area, 0.09290304, "m²", &["ft2", "ft²", "sqft", "sq ft"]),
    unit("mi²", Area, 2589988.110336, "km²", &["mi2", "mi²", "sq mi"]),
    unit("km/h", Speed, 1.0 / 3.6, "mph", &["km/h", "kmh", "kph", "kmph"]),
    unit("mph", Speed, 0.44704, "km/h", &["mph", "mi/h"]),
    unit("m/s", Speed, 1.0, "km/h", &["m/s", "mps"]),
    unit("kn", Speed, 1852.0 / 3600.0, "km/h", &["kn", "kt", "knot", "knots", "noeud", "noeuds", "nœud", "nœuds"]),
    unit("B", Data, 1.0, "KB", &["b", "byte", "bytes", "o", "octet", "octets"]),
    unit("KB", Data, 1e3, "MB", &["kb", "ko", "kilobyte", "kilobytes"]),
    unit("MB", Data, 1e6, "GB", &["mb", "mo", "megabyte", "megabytes"]),
    unit("GB", Data, 1e9, "MB", &["gb", "go", "gigabyte", "gigabytes"]),
    unit("TB", Data, 1e12, "GB", &["tb", "terabyte", "terabytes"]),
    unit("KiB", Data, 1024.0, "KB", &["kib"]),
    unit("MiB", Data, 1048576.0, "MB", &["mib"]),
    unit("GiB", Data, 1073741824.0, "GB", &["gib"]),
    unit("TiB", Data, 1099511627776.0, "TB", &["tib"]),
    unit("ms", Time, 0.001, "s", &["ms", "millisecond", "milliseconds", "milliseconde", "millisecondes"]),
    unit("s", Time, 1.0, "min", &["s", "sec", "secs", "second", "seconds", "seconde", "secondes"]),
    unit("min", Time, 60.0, "h", &["min", "mins", "minute", "minutes"]),
    unit("h", Time, 3600.0, "min", &["h", "hr", "hrs", "hour", "hours", "heure", "heures"]),
    unit("days", Time, 86400.0, "h", &["d", "day", "days", "j", "jour", "jours"]),
    unit("weeks", Time, 604800.0, "days", &["wk", "week", "weeks", "semaine", "semaines"]),
    unit("years", Time, 31557600.0, "days", &["yr", "year", "years", "an", "ans", "année", "années", "annee", "annees"]),
];

/// The unit named `name`, ignoring case.
pub fn find(name: &str) -> Option<&'static Unit> {
    let name = name.trim().to_lowercase();
    UNITS.iter().find(|u| u.names.contains(&name.as_str()) || u.symbol.to_lowercase() == name)
}

/// `value` in `from` expressed in `to`; both must measure the same kind.
pub fn convert(value: f64, from: &Unit, to: &Unit) -> f64 {
    (value + from.offset) * from.factor / to.factor - to.offset
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9 * b.abs().max(1.0)
    }

    #[test]
    fn conversions() {
        let u = |n| find(n).unwrap();
        assert!(close(convert(10.0, u("km"), u("miles")), 6.213711922373339));
        assert!(close(convert(100.0, u("°C"), u("fahrenheit")), 212.0));
        assert!(close(convert(-40.0, u("f"), u("c")), -40.0));
        assert!(close(convert(0.0, u("celsius"), u("K")), 273.15));
        assert!(close(convert(1.0, u("GiB"), u("mb")), 1073.741824));
        assert!(close(convert(2.0, u("jours"), u("h")), 48.0));
        assert_eq!(find("Fl Oz").unwrap().symbol, "fl oz");
        assert!(find("parsec").is_none());
    }

    /// Each default target is a unit of the same kind.
    #[test]
    fn defaults_exist() {
        for unit in UNITS {
            assert_eq!(find(unit.default_to).map(|t| t.kind), Some(unit.kind), "{}", unit.symbol);
        }
    }
}
