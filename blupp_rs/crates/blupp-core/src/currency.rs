use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurrencyInfo {
    pub code: &'static str,
    pub name: &'static str,
    pub symbol: &'static str,
    pub flag: &'static str,
    /// 1 MYR = X Foreign Currency
    pub rate_to_myr: f64,
}

pub struct CurrencyManager;

impl CurrencyManager {
    pub const SUPPORTED_CURRENCIES: &'static [CurrencyInfo] = &[
        CurrencyInfo {
            code: "MYR",
            name: "Malaysian Ringgit",
            symbol: "RM",
            flag: "🇲🇾",
            rate_to_myr: 1.0,
        },
        CurrencyInfo {
            code: "IDR",
            name: "Indonesian Rupiah",
            symbol: "Rp",
            flag: "🇮🇩",
            rate_to_myr: 3550.0,
        },
        CurrencyInfo {
            code: "SGD",
            name: "Singapore Dollar",
            symbol: "S$",
            flag: "🇸🇬",
            rate_to_myr: 0.302,
        },
        CurrencyInfo {
            code: "USD",
            name: "US Dollar",
            symbol: "$",
            flag: "🇺🇸",
            rate_to_myr: 0.226,
        },
        CurrencyInfo {
            code: "EUR",
            name: "Euro",
            symbol: "€",
            flag: "🇪🇺",
            rate_to_myr: 0.208,
        },
        CurrencyInfo {
            code: "GBP",
            name: "British Pound",
            symbol: "£",
            flag: "🇬🇧",
            rate_to_myr: 0.174,
        },
        CurrencyInfo {
            code: "THB",
            name: "Thai Baht",
            symbol: "฿",
            flag: "🇹🇭",
            rate_to_myr: 7.72,
        },
        CurrencyInfo {
            code: "JPY",
            name: "Japanese Yen",
            symbol: "¥",
            flag: "🇯🇵",
            rate_to_myr: 34.5,
        },
    ];

    pub fn get_currency(code: &str) -> &'static CurrencyInfo {
        let upper = code.trim().to_uppercase();
        Self::SUPPORTED_CURRENCIES
            .iter()
            .find(|c| c.code == upper)
            .unwrap_or(&Self::SUPPORTED_CURRENCIES[0])
    }

    /// Converts an amount from `from_code` to `to_code` using MYR as pivot.
    pub fn convert(amount: f64, from_code: &str, to_code: &str) -> f64 {
        if from_code.eq_ignore_ascii_case(to_code) {
            return amount;
        }
        let from_currency = Self::get_currency(from_code);
        let to_currency = Self::get_currency(to_code);
        let amount_in_myr = amount / from_currency.rate_to_myr;
        amount_in_myr * to_currency.rate_to_myr
    }

    /// Formats an amount using a currency code's symbol, matching CurrencyManager.format in Dart.
    pub fn format(amount: f64, currency_code: &str) -> String {
        let currency = Self::get_currency(currency_code);
        let is_negative = amount < 0.0;
        let abs_amount = amount.abs();
        let is_zero_decimal = currency.code == "IDR" || currency.code == "JPY";

        let fixed = if is_zero_decimal {
            format!("{:.0}", abs_amount)
        } else {
            format!("{:.2}", abs_amount)
        };

        let mut split = fixed.split('.');
        let integer_part = split.next().unwrap_or("0");
        let frac_part = split.next();

        let mut int_with_commas = String::with_capacity(integer_part.len() + integer_part.len() / 3);
        let chars: Vec<char> = integer_part.chars().collect();
        for (i, ch) in chars.iter().enumerate() {
            if i > 0 && (chars.len() - i) % 3 == 0 {
                int_with_commas.push(',');
            }
            int_with_commas.push(*ch);
        }

        let formatted = match (is_zero_decimal, frac_part) {
            (false, Some(frac)) => format!("{} {}.{}", currency.symbol, int_with_commas, frac),
            _ => format!("{} {}", currency.symbol, int_with_commas),
        };

        if is_negative {
            format!("-{}", formatted)
        } else {
            formatted
        }
    }

    /// Splits a formatted currency string at the last '.' into (whole, optional ".xx") for BluppAmountText.
    pub fn split_formatted_decimals(formatted: &str) -> (String, Option<String>) {
        if let Some(dot_idx) = formatted.rfind('.') {
            (
                formatted[..dot_idx].to_string(),
                Some(formatted[dot_idx..].to_string()),
            )
        } else {
            (formatted.to_string(), None)
        }
    }
}
