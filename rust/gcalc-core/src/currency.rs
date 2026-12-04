use std::collections::HashSet;

use crate::error::CalcError;
use crate::number::{Number, DEFAULT_PRECISION};

#[derive(Clone, Debug)]
pub struct Currency {
    pub name: String,
    pub display_name: String,
    pub symbol: String,
    pub rate: Option<Number>,
}

impl Currency {
    fn new(name: &str, display_name: &str, symbol: &str) -> Self {
        Currency {
            name: name.to_string(),
            display_name: display_name.to_string(),
            symbol: symbol.to_string(),
            rate: None,
        }
    }
}

/// Port of `CurrencyManager` / `Currency` (`lib/currency.vala`).
///
/// Live downloading is not performed here; the provider parsers accept the
/// already-downloaded XML/TSV payloads so they can be tested and called by the
/// host application.
#[derive(Clone, Debug, Default)]
pub struct CurrencyManager {
    currencies: Vec<Currency>,
    favorites: HashSet<String>,
}

impl CurrencyManager {
    pub fn new() -> Self {
        let mut manager = CurrencyManager {
            currencies: Vec::new(),
            favorites: HashSet::new(),
        };
        for (name, display, symbol) in CURRENCIES {
            manager
                .currencies
                .push(Currency::new(name, display, symbol));
        }
        manager
    }

    pub fn currencies(&self) -> &[Currency] {
        &self.currencies
    }

    pub fn is_favorite(&self, name: &str) -> bool {
        self.favorites.contains(name)
    }

    pub fn set_favorites<I, S>(&mut self, names: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.favorites = names.into_iter().map(Into::into).collect();
    }

    pub fn has_known_currency(&self, name: &str) -> bool {
        self.currencies.iter().any(|currency| currency.name == name)
    }

    pub fn get_currency(&self, name: &str) -> Option<&Currency> {
        let currency = self
            .currencies
            .iter()
            .find(|currency| currency.name == name)?;
        match &currency.rate {
            Some(rate) if !rate.is_zero() && !rate.is_negative() => Some(currency),
            _ => None,
        }
    }

    pub fn get_value(&self, name: &str) -> Option<Number> {
        self.get_currency(name)
            .and_then(|currency| currency.rate.clone())
    }

    pub fn set_rate(&mut self, name: &str, rate: Number) {
        if let Some(currency) = self
            .currencies
            .iter_mut()
            .find(|currency| currency.name == name)
        {
            currency.rate = Some(rate);
        }
    }

    pub fn set_rate_if_missing(&mut self, name: &str, rate: Number) {
        if self.get_currency(name).is_none() {
            self.set_rate(name, rate);
        }
    }

    pub fn add_currency(&mut self, name: &str) -> &mut Currency {
        if let Some(index) = self
            .currencies
            .iter()
            .position(|currency| currency.name == name)
        {
            return &mut self.currencies[index];
        }
        self.currencies.push(Currency::new(name, name, name));
        let last = self.currencies.len() - 1;
        &mut self.currencies[last]
    }

    pub fn currencies_eligible_for_autocompletion(
        &self,
        text: &str,
        favorite: bool,
    ) -> Vec<Currency> {
        let upper = text.to_uppercase();
        self.currencies
            .iter()
            .filter(|currency| {
                currency.name.to_uppercase().starts_with(&upper)
                    && self.is_favorite(&currency.name) == favorite
            })
            .cloned()
            .collect()
    }

    fn parse_number(text: &str) -> Option<Number> {
        Number::from_str(text, DEFAULT_PRECISION).ok()
    }

    /// Parse the European Central Bank `eurofxref-daily.xml` payload.
    pub fn load_ecb(&mut self, xml: &str) -> bool {
        let eur = match self.get_value("EUR") {
            Some(value) => value,
            None => return false,
        };
        let date = attribute(xml, "time");

        for tag in tags(xml, "Cube") {
            let currency = match attribute(tag, "currency") {
                Some(value) => value,
                None => continue,
            };
            let rate = match attribute(tag, "rate") {
                Some(value) => value,
                None => continue,
            };
            if self.get_currency(currency).is_none() {
                if let Some(value) = Self::parse_number(rate) {
                    self.set_rate(currency, eur.mul(&value));
                }
            }
        }

        for (name, value) in FIXED_ECB_RATES {
            if let Some(value) = Self::parse_number(value) {
                if let Ok(rate) = eur.div(&value) {
                    self.set_rate(name, rate);
                }
            }
        }
        let _ = date;
        true
    }

    /// Parse the IMF `rms_five.xls` tab-separated payload.
    pub fn load_imf(&mut self, data: &str) -> bool {
        let mut in_data = false;
        let mut headers: Option<Vec<String>> = None;

        for raw_line in data.split('\n') {
            let line = raw_line.trim();
            if line.is_empty() {
                if !in_data {
                    in_data = true;
                    continue;
                }
                break;
            }
            if !in_data {
                continue;
            }

            let tokens: Vec<String> = line.split('\t').map(|token| token.to_string()).collect();
            if tokens.first().map(String::as_str) != Some("Currency") && headers.is_some() {
                let mut value_index = 1;
                while value_index < tokens.len() && tokens[value_index].trim().is_empty() {
                    value_index += 1;
                }
                if value_index < tokens.len() {
                    let raw_name = tokens[0].trim();
                    if let Some(symbol) = imf_name_map(raw_name) {
                        if self.get_currency(symbol).is_none() {
                            if let Some(value) = Self::parse_number(tokens[value_index].trim()) {
                                if let Ok(rate) = Number::integer(DEFAULT_PRECISION, 1).div(&value)
                                {
                                    self.set_rate(symbol, rate);
                                }
                            }
                        }
                    }
                }
            } else {
                headers = Some(tokens);
            }
        }
        let _ = headers;
        true
    }

    /// Parse the United Nations Treasury `un-daily.xls` payload.
    pub fn load_unt(&mut self, data: &str) -> bool {
        let usd = match self.get_value("USD") {
            Some(value) => value,
            None => return false,
        };
        let mut in_data = false;

        for raw_line in data.split('\n') {
            let line = raw_line.trim_end_matches('\r').trim();
            if line.is_empty() {
                if !in_data {
                    in_data = true;
                    continue;
                }
                break;
            }
            if !in_data {
                continue;
            }
            let tokens: Vec<&str> = line.split('\t').collect();
            if tokens.len() > 4 {
                let name = tokens[2].trim();
                let value = tokens[4].trim();
                if !name.is_empty()
                    && !value.is_empty()
                    && self.get_currency(name).is_none()
                    && self.has_known_currency(name)
                {
                    if let Some(rate) = Self::parse_number(value) {
                        self.set_rate(name, usd.mul(&rate));
                    }
                }
            }
        }
        true
    }

    /// Parse the Bank of Canada XML payload for one currency.
    pub fn load_boc(&mut self, xml: &str, currency: &str) -> bool {
        let cad = match self.get_value("CAD") {
            Some(value) => value,
            None => return false,
        };
        let mut last_value: Option<String> = None;
        for block in blocks(xml, "o") {
            if let Some(value) = element_text(block, "v") {
                last_value = Some(value.to_string());
            }
        }
        if let Some(value) = last_value {
            if let Some(rate) = Self::parse_number(value.trim()) {
                if let Ok(converted) = cad.div(&rate) {
                    self.set_rate(currency, converted);
                }
            }
        }
        true
    }

    /// Convenience: register a provider payload for all built-in providers.
    pub fn load_providers(&mut self, ecb: Option<&str>, imf: Option<&str>, unt: Option<&str>) {
        if let Some(data) = imf {
            self.load_imf(data);
        }
        if let Some(data) = unt {
            self.load_unt(data);
        }
        if let Some(data) = ecb {
            self.load_ecb(data);
        }
    }

    pub fn result_as_f64(&self, name: &str) -> Result<f64, CalcError> {
        self.get_value(name)
            .map(|value| value.to_f64())
            .ok_or(CalcError::UnknownRate)
    }
}

fn imf_name_map(name: &str) -> Option<&'static str> {
    let symbol = match name {
        "Euro" => "EUR",
        "Japanese yen" => "JPY",
        "U.K. pound" => "GBP",
        "U.S. dollar" => "USD",
        "Algerian dinar" => "DZD",
        "Australian dollar" => "AUD",
        "Botswana pula" => "BWP",
        "Brazilian real" => "BRL",
        "Brunei dollar" => "BND",
        "Canadian dollar" => "CAD",
        "Chilean peso" => "CLP",
        "Chinese yuan" => "CNY",
        "Czech koruna" => "CZK",
        "Danish krone" => "DKK",
        "Indian rupee" => "INR",
        "Israeli New Shekel" => "ILS",
        "Korean won" => "KRW",
        "Kuwaiti dinar" => "KWD",
        "Malaysian ringgit" => "MYR",
        "Mauritian rupee" => "MUR",
        "Mexican peso" => "MXN",
        "New Zealand dollar" => "NZD",
        "Norwegian krone" => "NOK",
        "Omani rial" => "OMR",
        "Peruvian sol" => "PEN",
        "Philippine peso" => "PHP",
        "Polish zloty" => "PLN",
        "Qatari riyal" => "QAR",
        "Saudi Arabian riyal" => "SAR",
        "Singapore dollar" => "SGD",
        "Swedish krona" => "SEK",
        "Swiss franc" => "CHF",
        "Thai baht" => "THB",
        "Trinidadian dollar" => "TTD",
        "U.A.E. dirham" => "AED",
        "Uruguayan peso" => "UYU",
        _ => return None,
    };
    Some(symbol)
}

fn attribute<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=\"");
    let start = text.find(&needle)? + needle.len();
    let rest = &text[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn tags<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    let marker = format!("<{name}");
    let mut result = Vec::new();
    let mut rest = text;
    while let Some(position) = rest.find(&marker) {
        let after = &rest[position..];
        let end = after.find('>').unwrap_or(after.len());
        result.push(&after[..end]);
        rest = &after[end.min(after.len())..];
        if rest.is_empty() {
            break;
        }
    }
    result
}

fn blocks<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    let open = format!("<{name}");
    let close = format!("</{name}>");
    let mut result = Vec::new();
    let mut rest = text;
    while let Some(position) = rest.find(&open) {
        let after = &rest[position..];
        if let Some(end) = after.find(&close) {
            let finish = end + close.len();
            result.push(&after[..finish]);
            rest = &after[finish..];
        } else {
            result.push(after);
            break;
        }
    }
    result
}

fn element_text<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    let start = text.find(&open)? + open.len();
    let rest = &text[start..];
    let end = rest.find(&close)?;
    Some(&rest[..end])
}

const FIXED_ECB_RATES: &[(&str, &str)] = &[
    ("RSD", "0.0085"),
    ("XAF", "0.00152449"),
    ("XOF", "0.00152449"),
];

pub const CURRENCIES: &[(&str, &str, &str)] = &[
    ("AED", "UAE Dirham", "إ.د"),
    ("AMD", "Armenian Dram", "֏"),
    ("ARS", "Argentine Peso", "$"),
    ("AUD", "Australian Dollar", "$"),
    ("AZN", "Azerbaijan Manat", "₼"),
    ("BDT", "Bangladeshi Taka", "৳"),
    ("BHD", "Bahraini Dinar", ".ب.د"),
    ("BND", "Brunei Dollar", "$"),
    ("BRL", "Brazilian Real", "R$"),
    ("BWP", "Botswana Pula", "P"),
    ("CAD", "Canadian Dollar", "$"),
    ("CHF", "Swiss Franc", "Fr"),
    ("CLP", "Chilean Peso", "$"),
    ("CNY", "Chinese Yuan", "¥"),
    ("COP", "Colombian Peso", "$"),
    ("CZK", "Czech Koruna", "Kč"),
    ("DKK", "Danish Krone", "kr"),
    ("DZD", "Algerian Dinar", "ج.د"),
    ("EGP", "Egyptian Pound", "£E"),
    ("EUR", "Euro", "€"),
    ("GBP", "British Pound Sterling", "£"),
    ("HKD", "Hong Kong Dollar", "$"),
    ("HUF", "Hungarian Forint", "Ft"),
    ("IDR", "Indonesian Rupiah", "Rp"),
    ("ILS", "Israeli New Shekel", "₪"),
    ("INR", "Indian Rupee", "₹"),
    ("IRR", "Iranian Rial", "﷼"),
    ("ISK", "Icelandic Krona", "kr"),
    ("JPY", "Japanese Yen", "¥"),
    ("JMD", "Jamaican Dollar", "$"),
    ("KRW", "South Korean Won", "₩"),
    ("KGS", "Kyrgyzstan Som", "сом"),
    ("KWD", "Kuwaiti Dinar", "ك.د"),
    ("KZT", "Kazakhstani Tenge", "₸"),
    ("LKR", "Sri Lankan Rupee", "Rs"),
    ("LYD", "Libyan Dinar", "د.ل"),
    ("MUR", "Mauritian Rupee", "Rs"),
    ("MXN", "Mexican Peso", "$"),
    ("MYR", "Malaysian Ringgit", "RM"),
    ("NGN", "Nigerian Naira", "₦"),
    ("NOK", "Norwegian Krone", "kr"),
    ("NPR", "Nepalese Rupee", "Rs"),
    ("NZD", "New Zealand Dollar", "$"),
    ("OMR", "Omani Rial", "ع.ر."),
    ("PEN", "Peruvian Nuevo Sol", "S/."),
    ("PHP", "Philippine Peso", "₱"),
    ("PKR", "Pakistani Rupee", "Rs"),
    ("PLN", "Polish Złoty", "zł"),
    ("QAR", "Qatari Riyal", "ق.ر"),
    ("RON", "New Romanian Leu", "L"),
    ("RUB", "Russian Ruble", "₽"),
    ("RSD", "Serbian Dinar", "дин"),
    ("SAR", "Saudi Riyal", "س.ر"),
    ("SEK", "Swedish Krona", "kr"),
    ("SGD", "Singapore Dollar", "$"),
    ("THB", "Thai Baht", "฿"),
    ("TND", "Tunisian Dinar", "ت.د"),
    ("TRY", "Turkish Lira", "₺"),
    ("TTD", "T&T Dollar", "$"),
    ("TWD", "New Taiwan Dollar", "NT$"),
    ("UAH", "Ukrainian Hryvnia", "₴"),
    ("USD", "US Dollar", "$"),
    ("UYU", "Uruguayan Peso", "$"),
    ("UZS", "Uzbekistani Sum", "сўм"),
    ("VND", "Vietnamese Dong", "₫"),
    ("XAF", "Central African CFA Franc", "F.CFA"),
    ("XOF", "West African CFA Franc", "F.CFA"),
    ("ZAR", "South African Rand", "R"),
];
