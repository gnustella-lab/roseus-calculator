use crate::error::CalcError;
use crate::number::Number;

const DIGITS: [char; 16] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F',
];
const SUB_DIGITS: [char; 10] = ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'];
const SUPER_DIGITS: [char; 16] = [
    '⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹', 'ᴬ', 'ᴮ', 'ᶜ', 'ᴰ', 'ᴱ', 'ᶠ',
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DisplayFormat {
    #[default]
    Automatic,
    Fixed,
    Scientific,
    Engineering,
}

/// Port of `Serializer` (`lib/serializer.vala`).
#[derive(Clone, Debug)]
pub struct Serializer {
    pub format: DisplayFormat,
    pub number_base: u32,
    pub representation_base: u32,
    pub leading_digits: i32,
    pub trailing_digits: i32,
    pub show_thousands_separators: bool,
    pub show_trailing_zeroes: bool,
    pub radix: char,
    pub thousands_separator: char,
    pub thousands_separator_count: usize,
    pub check_fixed_max: bool,
    pub fixed_max: Option<Number>,
}

impl Default for Serializer {
    fn default() -> Self {
        Serializer {
            format: DisplayFormat::Automatic,
            number_base: 10,
            representation_base: 10,
            leading_digits: 12,
            trailing_digits: 9,
            show_thousands_separators: false,
            show_trailing_zeroes: false,
            radix: '.',
            thousands_separator: ' ',
            thousands_separator_count: 3,
            check_fixed_max: true,
            fixed_max: None,
        }
    }
}

impl Serializer {
    pub fn new(format: DisplayFormat, number_base: u32, trailing_digits: i32) -> Self {
        Serializer {
            format,
            number_base,
            representation_base: number_base,
            trailing_digits,
            ..Serializer::default()
        }
    }

    pub fn to_string(&self, value: &Number) -> String {
        self.try_to_string(value)
            .unwrap_or_else(|_| value.to_complex_f64().0.to_string())
    }

    pub fn try_to_string(&self, value: &Number) -> Result<String, CalcError> {
        if !value.is_finite() {
            if value.is_nan() {
                return Ok("NaN".to_string());
            }
            return Ok(if value.real_component().is_negative() {
                "−∞".to_string()
            } else {
                "∞".to_string()
            });
        }

        if self.representation_base != self.number_base {
            let mut digits = 0;
            return self.cast_to_string(value, &mut digits);
        }

        match self.format {
            DisplayFormat::Automatic => self.automatic_string(value),
            DisplayFormat::Fixed => {
                let mut digits = 0;
                self.cast_to_string(value, &mut digits)
            }
            DisplayFormat::Scientific => {
                if self.representation_base == 10 {
                    self.exponential_string(value, false)
                } else {
                    self.automatic_string(value)
                }
            }
            DisplayFormat::Engineering => {
                if self.representation_base == 10 {
                    self.exponential_string(value, true)
                } else {
                    self.automatic_string(value)
                }
            }
        }
    }

    pub fn to_dms_string(&self, value: &Number) -> String {
        let degrees = value.trunc();
        let remaining = value.sub(&degrees);
        let minutes_total = remaining.mul(&Number::integer(value.precision(), 60));
        let minutes = minutes_total.trunc();
        let seconds = minutes_total
            .sub(&minutes)
            .mul(&Number::integer(value.precision(), 60));
        format!(
            "{}°{}′{}″",
            self.to_string(&degrees),
            self.to_string(&minutes),
            self.to_string(&seconds)
        )
    }

    fn zero_string(&self) -> String {
        let mut digits = 0;
        self.cast_to_string(
            &Number::integer(crate::number::DEFAULT_PRECISION, 0),
            &mut digits,
        )
        .unwrap_or_else(|_| "0".to_string())
    }

    fn automatic_string(&self, value: &Number) -> Result<String, CalcError> {
        let mut digits = 0;
        let text = self.cast_to_string(value, &mut digits)?;
        let zero = self.zero_string();
        let limit = match self.representation_base {
            2 => 64,
            8 => 22,
            16 => 16,
            _ => self.leading_digits as usize,
        };
        if digits <= limit && text != zero {
            Ok(text)
        } else {
            self.exponential_string(value, false)
        }
    }

    fn cast_to_string(&self, value: &Number, digits: &mut usize) -> Result<String, CalcError> {
        let real = value.real_component();
        let mut text = self.cast_real(&real, false, digits)?;

        if value.is_complex() {
            let imaginary = value.imaginary_component();
            let zero = self.zero_string();
            let mut force_sign = true;
            if text == zero {
                text.clear();
                force_sign = false;
            }
            let mut imaginary_digits = 0;
            let imaginary_text = self.cast_real(&imaginary, force_sign, &mut imaginary_digits)?;
            *digits = (*digits).max(imaginary_digits);

            let plus_zero = format!("+{zero}");
            let minus_zero = format!("−{zero}");
            if imaginary_text == zero || imaginary_text == plus_zero || imaginary_text == minus_zero
            {
                if text.is_empty() {
                    text = zero;
                }
            } else if imaginary_text == "1" {
                text.push('i');
            } else if imaginary_text == "+1" {
                text.push_str("+i");
            } else if imaginary_text == "−1" {
                text.push_str("−i");
            } else {
                text.push_str(&imaginary_text);
                text.push('i');
            }
        }

        Ok(text)
    }

    fn cast_real(
        &self,
        value: &Number,
        force_sign: bool,
        digits: &mut usize,
    ) -> Result<String, CalcError> {
        let precision = value.precision();
        let negative = value.is_negative();
        let number = value.abs();

        if self.check_fixed_max {
            if let Some(max) = &self.fixed_max {
                if number.partial_cmp(max) == Some(std::cmp::Ordering::Greater) {
                    return Err(CalcError::ResourceLimit(
                        "The result is too long to display in fixed format. Try other result formats"
                            .to_string(),
                    ));
                }
            }
        }

        let base = Number::integer(precision, self.number_base as i64);
        let two = Number::integer(precision, 2);

        let mut factor = Number::integer(precision, 1);
        for _ in 0..self.trailing_digits.max(0) {
            factor = factor.div(&base)?;
        }
        factor = factor.div(&two)?;

        let rounded = number.add(&factor);
        let integer_part = rounded.floor();
        let integer = integer_part
            .to_integer()
            .unwrap_or_else(|| rug::Integer::from(0));

        let base_integer = rug::Integer::from(self.number_base);
        let mut integer_digits = Vec::new();
        let mut remaining = integer;
        if remaining.is_zero() {
            integer_digits.push('0');
        } else {
            while !remaining.is_zero() {
                let digit = remaining.clone() % base_integer.clone();
                let index = digit.to_u32().unwrap_or(0) as usize;
                integer_digits.push(DIGITS.get(index).copied().unwrap_or('?'));
                remaining /= base_integer.clone();
            }
            integer_digits.reverse();
        }

        let mut integer_text = String::new();
        if self.show_thousands_separators {
            let count = self.thousands_separator_count.max(1);
            let len = integer_digits.len();
            for (index, digit) in integer_digits.iter().enumerate() {
                if index > 0 && (len - index) % count == 0 {
                    integer_text.push(self.thousands_separator);
                }
                integer_text.push(*digit);
            }
        } else {
            integer_text = integer_digits.iter().collect();
        }

        *digits += integer_digits.len();

        let mut fraction = rounded.fractional_part();
        let mut fraction_text = String::new();
        let mut last_non_zero = 0usize;
        for _ in 0..self.trailing_digits.max(0) {
            if fraction.is_zero() {
                break;
            }
            fraction = fraction.mul(&base);
            let digit = fraction.floor();
            let index = digit.to_integer().and_then(|d| d.to_u32()).unwrap_or(0) as usize;
            fraction_text.push(DIGITS.get(index).copied().unwrap_or('?'));
            if index != 0 {
                last_non_zero = fraction_text.len();
            }
            fraction = fraction.sub(&digit);
        }

        if !self.show_trailing_zeroes || self.trailing_digits == 0 {
            fraction_text.truncate(last_non_zero);
        }

        let mut text = String::new();
        let is_zero = integer_text == "0" && fraction_text.is_empty();
        if !is_zero || force_sign {
            if negative {
                text.push('−');
            } else if force_sign {
                text.push('+');
            }
        }
        text.push_str(&integer_text);

        let mut last_non_zero = text.chars().count();
        if self.trailing_digits > 0 {
            text.push(self.radix);
            for digit in fraction_text.chars() {
                text.push(digit);
                if digit != '0' {
                    last_non_zero = text.chars().count();
                }
            }
        }

        if !self.show_trailing_zeroes || self.trailing_digits == 0 {
            truncate_chars(&mut text, last_non_zero);
        }

        if self.representation_base != self.number_base {
            let mut multiplier = 1u32;
            while self.representation_base / multiplier != 0 {
                multiplier *= 10;
            }
            while multiplier != 1 {
                multiplier /= 10;
                let digit = (self.representation_base / multiplier) % 10;
                text.push(SUB_DIGITS[digit as usize]);
            }
        }

        Ok(text)
    }

    fn exponential_string(&self, value: &Number, engineering: bool) -> Result<String, CalcError> {
        let mut text = String::new();
        let real = value.real_component();
        let exponent = self.exponential_real(&real, engineering, false, &mut text)?;
        Self::append_exponent(&mut text, exponent, self.number_base);

        if value.is_complex() {
            let imaginary = value.imaginary_component();
            let zero = self.zero_string();
            let mut force_sign = true;
            if text == zero {
                text.clear();
                force_sign = false;
            }
            let mut imaginary_text = String::new();
            let exponent =
                self.exponential_real(&imaginary, engineering, force_sign, &mut imaginary_text)?;
            if imaginary_text == "0" || imaginary_text == "+0" || imaginary_text == "−0" {
                // Imaginary part rounds away.
            } else if imaginary_text == "1" {
                text.push('i');
            } else if imaginary_text == "+1" {
                text.push_str("+i");
            } else if imaginary_text == "−1" {
                text.push_str("−i");
            } else {
                text.push_str(&imaginary_text);
                text.push('i');
            }
            Self::append_exponent(&mut text, exponent, self.number_base);
        }

        Ok(text)
    }

    fn exponential_real(
        &self,
        value: &Number,
        engineering: bool,
        force_sign: bool,
        text: &mut String,
    ) -> Result<i64, CalcError> {
        let precision = value.precision();
        if value.is_negative() {
            text.push('−');
        } else if force_sign {
            text.push('+');
        }

        let mut mantissa = value.abs();
        let mut exponent: i64 = 0;
        if !mantissa.is_zero() {
            let base = Number::integer(precision, self.number_base as i64);
            let logarithm = mantissa.log(&base)?;
            exponent = logarithm
                .floor()
                .to_integer()
                .and_then(|v| v.to_i64())
                .unwrap_or(0);
            if engineering && exponent % 3 != 0 {
                exponent -= if exponent > 0 {
                    exponent % 3
                } else {
                    exponent % 3 + 3
                };
            }
            mantissa = mantissa.div(&{
                let exponent_number = Number::integer(precision, exponent);
                let mut budget = crate::budget::EvaluationBudget::default();
                base.pow(&exponent_number, &mut budget)?
            })?;
        }

        let mut digits = 0;
        let mantissa_text = self.cast_real(&mantissa, force_sign, &mut digits)?;
        if engineering && mantissa_text.starts_with("1000") {
            let mut updated = String::from("1");
            updated.push_str(&mantissa_text[4..]);
            text.push_str(&updated);
            return Ok(exponent + 3);
        }
        if !engineering && mantissa_text.starts_with("10") {
            let mut updated = String::from("1");
            updated.push_str(&mantissa_text[2..]);
            text.push_str(&updated);
            return Ok(exponent + 1);
        }
        text.push_str(&mantissa_text);
        Ok(exponent)
    }

    fn append_exponent(text: &mut String, exponent: i64, number_base: u32) {
        if exponent == 0 {
            return;
        }
        text.push_str("×10");
        let mut remaining = exponent;
        if remaining < 0 {
            remaining = -remaining;
            text.push('⁻');
        }
        let mut buffer = Vec::new();
        let base = if number_base < 2 { 10 } else { number_base };
        loop {
            let index = (remaining % base as i64) as usize;
            buffer.push(SUPER_DIGITS.get(index).copied().unwrap_or('⁰'));
            remaining /= base as i64;
            if remaining == 0 {
                break;
            }
        }
        for digit in buffer.iter().rev() {
            text.push(*digit);
        }
    }
}

fn truncate_chars(text: &mut String, length: usize) {
    if text.chars().count() <= length {
        return;
    }
    let byte_index = text
        .char_indices()
        .nth(length)
        .map(|(index, _)| index)
        .unwrap_or_else(|| text.len());
    text.truncate(byte_index);
}
