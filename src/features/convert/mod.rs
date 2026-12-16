//! Conversions typed in the root search: "10 km to mi", "100 °F en °C", "2 GiB", "50 € in usd".
//! Without a target, a unit is converted to its usual counterpart (km to miles, euros to dollars).

pub mod rates;
mod units;
pub mod view;

pub use rates::Rates;

use super::calculator;
use units::Unit;

/// Words between the amount and the target unit.
const SEPARATORS: [&str; 7] = [" to ", " in ", " en ", " as ", " -> ", " → ", " = "];
const SIGNIFICANT: i32 = 6;

#[derive(Clone, Debug, PartialEq)]
pub struct Conversion {
    /// The amount as typed, normalized: "10 km".
    pub input: String,
    /// The number alone, as copied: "6.21371".
    pub answer: String,
    pub unit: String,
    /// The rates' publication day, for money.
    pub rates_date: Option<String>,
}

/// What an amount is counted in.
enum Measure {
    Unit(&'static Unit),
    /// An ISO code with a known rate.
    Currency(String),
}

impl Measure {
    fn find(name: &str, rates: &Rates) -> Option<Measure> {
        if let Some(u) = units::find(name) {
            return Some(Measure::Unit(u));
        }
        let code = match name.trim().to_lowercase().as_str() {
            "€" | "euro" | "euros" => "EUR".to_string(),
            "$" | "dollar" | "dollars" => "USD".to_string(),
            "£" => "GBP".to_string(),
            "¥" | "yen" => "JPY".to_string(),
            other if other.len() == 3 && other.chars().all(|c| c.is_ascii_alphabetic()) => other.to_uppercase(),
            _ => return None,
        };
        rates.per_euro(&code).map(|_| Measure::Currency(code))
    }

    fn default_target(&self, rates: &Rates) -> Option<Measure> {
        match self {
            Measure::Unit(u) => units::find(u.default_to).map(Measure::Unit),
            Measure::Currency(code) => Measure::find(if code == "EUR" { "USD" } else { "EUR" }, rates),
        }
    }

    fn symbol(&self) -> &str {
        match self {
            Measure::Unit(u) => u.symbol,
            Measure::Currency(code) => code,
        }
    }
}

/// The conversion `query` asks for, if it is one.
pub fn convert(query: &str, rates: &Rates) -> Option<Conversion> {
    let (value, rest) = split_amount(query.trim())?;
    let (from, to) = measures(&rest, rates)?;
    let (result, rates_date) = match (&from, &to) {
        (Measure::Unit(a), Measure::Unit(b)) if a.kind == b.kind && a != b => (units::convert(value, a, b), None),
        (Measure::Currency(a), Measure::Currency(b)) if a != b => {
            let euros = value / rates.per_euro(a)?;
            (euros * rates.per_euro(b)?, Some(rates.date.clone()))
        }
        _ => return None,
    };
    let answer = if rates_date.is_some() { round_money(result) } else { round_significant(result) };
    Some(Conversion {
        input: format!("{} {}", calculator::format(value), from.symbol()),
        answer: calculator::format(answer),
        unit: to.symbol().to_string(),
        rates_date,
    })
}

/// The currencies the European Central Bank publishes rates for.
const CURRENCY_CODES: [&str; 31] = [
    "EUR", "USD", "JPY", "BGN", "CZK", "DKK", "GBP", "HUF", "PLN", "RON", "SEK", "CHF", "ISK", "NOK", "TRY", "AUD",
    "BRL", "CAD", "CNY", "HKD", "IDR", "ILS", "INR", "KRW", "MXN", "MYR", "NZD", "PHP", "SGD", "THB", "ZAR",
];

/// Whether `query` converts an amount of money, so exchange rates are worth fetching; it doesn't need
/// the rates to tell.
pub fn asks_for_currency(query: &str) -> bool {
    let Some((_, rest)) = split_amount(query.trim()) else { return false };
    let first = rest.split_whitespace().next().unwrap_or("").to_lowercase();
    matches!(first.as_str(), "€" | "$" | "£" | "¥" | "euro" | "euros" | "dollar" | "dollars" | "yen")
        || CURRENCY_CODES.iter().any(|c| c.eq_ignore_ascii_case(&first))
}

/// The leading number and what follows it. A currency sign may come first, as in "$20".
fn split_amount(q: &str) -> Option<(f64, String)> {
    let sign = ["€", "$", "£", "¥"].into_iter().find(|s| q.starts_with(s));
    let body = sign.map_or(q, |s| q[s.len()..].trim_start());
    let end = body
        .char_indices()
        .find(|&(i, c)| !(c.is_ascii_digit() || c == '.' || c == ',' || (i == 0 && (c == '-' || c == '+'))))
        .map_or(body.len(), |(i, _)| i);
    let number = &body[..end];
    if !number.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let value: f64 = number.replace(',', ".").parse().ok()?;
    let rest = body[end..].trim();
    let rest = match sign {
        Some(s) => format!("{s} {rest}"),
        None => rest.to_string(),
    };
    Some((value, rest))
}

/// The unit converted from and the one converted to: "km to mi", or "km" alone.
fn measures(rest: &str, rates: &Rates) -> Option<(Measure, Measure)> {
    let lower = rest.to_lowercase();
    for sep in SEPARATORS {
        for (i, _) in lower.match_indices(sep) {
            let (from, to) = (&rest[..i], &rest[i + sep.len()..]);
            if let (Some(a), Some(b)) = (Measure::find(from, rates), Measure::find(to, rates)) {
                return Some((a, b));
            }
        }
    }
    let from = Measure::find(rest, rates)?;
    let to = from.default_target(rates)?;
    Some((from, to))
}

fn round_significant(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let scale = 10f64.powi(SIGNIFICANT - 1 - x.abs().log10().floor() as i32);
    (x * scale).round() / scale
}

/// Cents, or more digits for amounts below one.
fn round_money(x: f64) -> f64 {
    if x.abs() < 1.0 {
        round_significant(x)
    } else {
        (x * 100.0).round() / 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rates() -> Rates {
        Rates::with(&[("USD", 1.25), ("GBP", 0.8), ("JPY", 160.0)])
    }

    fn answer(q: &str) -> Option<String> {
        convert(q, &rates()).map(|c| format!("{} {}", c.answer, c.unit))
    }

    #[test]
    fn tells_money_from_units_without_rates() {
        for q in ["50 € to usd", "$20", "100 eur", "10 chf en eur", "3 euros", "1000 jpy"] {
            assert!(asks_for_currency(q), "{q}");
        }
        for q in ["10 km to mi", "12*7", "eur", "100 °F en °C", "hello"] {
            assert!(!asks_for_currency(q), "{q}");
        }
    }

    #[test]
    fn units() {
        assert_eq!(answer("10 km to mi").as_deref(), Some("6.21371 mi"));
        assert_eq!(answer("10km").as_deref(), Some("6.21371 mi"));
        assert_eq!(answer("100 °C en °F").as_deref(), Some("212 °F"));
        assert_eq!(answer("-40 f in c").as_deref(), Some("-40 °C"));
        assert_eq!(answer("1,5 kg").as_deref(), Some("3.30693 lb"));
        assert_eq!(answer("12 in in cm").as_deref(), Some("30.48 cm"));
        assert_eq!(answer("1 GiB -> mb").as_deref(), Some("1073.74 MB"));
        assert_eq!(answer("3 jours en heures").as_deref(), Some("72 h"));
        assert_eq!(answer("10 km to kg"), None);
        assert_eq!(answer("10"), None);
        assert_eq!(answer("km"), None);
        assert_eq!(answer("2+2"), None);
    }

    #[test]
    fn money() {
        assert_eq!(answer("100 eur").as_deref(), Some("125 USD"));
        assert_eq!(answer("$20 in gbp").as_deref(), Some("12.8 GBP"));
        assert_eq!(answer("50 € to ¥").as_deref(), Some("8000 JPY"));
        assert_eq!(answer("1 jpy to eur").as_deref(), Some("0.00625 EUR"));
        assert_eq!(answer("10 xyz"), None);
        let c = convert("8 gbp", &rates()).unwrap();
        assert_eq!((c.input.as_str(), c.answer.as_str(), c.rates_date.as_deref()), ("8 GBP", "10", Some("2026-01-02")));
    }
}
