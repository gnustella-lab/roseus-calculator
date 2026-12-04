use std::cmp::Ordering;

use rug::float::Constant;
use rug::ops::Pow;
use rug::{Complex, Float, Integer};

use crate::budget::EvaluationBudget;
use crate::error::CalcError;

/// Default working precision, in bits. Matches `Number.precision` in
/// `lib/number.vala` (1000 bits).
pub const DEFAULT_PRECISION: u32 = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AngleUnit {
    #[default]
    Radians,
    Degrees,
    Gradians,
}

fn normalize_precision(precision: u32) -> u32 {
    if precision == 0 {
        DEFAULT_PRECISION
    } else {
        precision
    }
}

/// Arbitrary-precision complex number backed by MPC (via the `rug` crate).
///
/// Port of `Number` (`lib/number.vala`). Values carry a real and an imaginary
/// part even when the imaginary part is zero, matching the Vala implementation.
#[derive(Clone, Debug)]
pub struct Number {
    precision: u32,
    value: Complex,
}

impl Number {
    pub fn new(precision: u32) -> Self {
        let precision = normalize_precision(precision);
        Number {
            precision,
            value: Complex::new(precision),
        }
    }

    fn wrap(precision: u32, value: Complex) -> Self {
        Number {
            precision: normalize_precision(precision),
            value,
        }
    }

    fn wrap_real(precision: u32, value: Float) -> Self {
        let precision = normalize_precision(precision);
        let mut complex = Complex::new(precision);
        *complex.mut_real() = value;
        Number {
            precision,
            value: complex,
        }
    }

    fn wrap_parts(precision: u32, real: Float, imag: Float) -> Self {
        let precision = normalize_precision(precision);
        let mut complex = Complex::new(precision);
        *complex.mut_real() = real;
        *complex.mut_imag() = imag;
        Number {
            precision,
            value: complex,
        }
    }

    pub fn integer(precision: u32, value: i64) -> Self {
        let precision = normalize_precision(precision);
        Number::wrap_real(precision, Float::with_val(precision, value))
    }

    pub fn from_i64(value: i64) -> Self {
        Self::integer(DEFAULT_PRECISION, value)
    }

    pub fn from_u64(value: u64) -> Self {
        let precision = DEFAULT_PRECISION;
        Number::wrap_real(precision, Float::with_val(precision, value))
    }

    pub fn from_f64(value: f64) -> Self {
        let precision = DEFAULT_PRECISION;
        Number::wrap_real(precision, Float::with_val(precision, value))
    }

    pub fn from_parts(real: f64, imag: f64) -> Self {
        let precision = DEFAULT_PRECISION;
        Number::wrap_parts(
            precision,
            Float::with_val(precision, real),
            Float::with_val(precision, imag),
        )
    }

    pub fn i(precision: u32) -> Self {
        let precision = normalize_precision(precision);
        Number::wrap_parts(
            precision,
            Float::new(precision),
            Float::with_val(precision, 1u32),
        )
    }

    /// Parse `text` in an explicit numeric base (the calculator's `number_base`).
    ///
    /// Mirrors Vala's `mp_set_from_string`, which accepts a leading sign and
    /// digits valid for the base. A trailing subdigit suffix (`2₁₀`) overrides
    /// the surrounding base.
    pub fn from_str_radix(text: &str, radix: u32, precision: u32) -> Result<Self, CalcError> {
        let precision = normalize_precision(precision);
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err(CalcError::Invalid);
        }

        let lowered = trimmed.to_ascii_lowercase();
        let (radix, digits) = if let Some(digits) = lowered.strip_prefix("0x") {
            (16u32, digits)
        } else if let Some(digits) = lowered.strip_prefix("0b") {
            (2u32, digits)
        } else if let Some(digits) = lowered.strip_prefix("0o") {
            (8u32, digits)
        } else {
            (radix, trimmed)
        };

        // A subdigit suffix such as `1010₂` reinterprets the literal's base.
        let (digits, radix) = split_subdigit_base(digits).unwrap_or((digits, radix));

        let (negative, body) = match digits.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, digits.strip_prefix('−').unwrap_or(digits)),
        };
        if body.is_empty() {
            return Err(CalcError::Invalid);
        }

        // Base 10 literals may carry a fractional part and an exponent; only
        // non-decimal bases are restricted to pure integers.
        if radix == 10 {
            let text = if negative {
                format!("-{body}")
            } else {
                body.to_string()
            };
            let parsed = Float::parse(&text).map_err(|_| CalcError::Invalid)?;
            return Ok(Number::wrap_real(
                precision,
                Float::with_val(precision, parsed),
            ));
        }

        let integer =
            Integer::from_str_radix(body, radix as i32).map_err(|_| CalcError::Invalid)?;
        let value = if negative { -integer } else { integer };
        Ok(Number::wrap_real(
            precision,
            Float::with_val(precision, value),
        ))
    }

    /// Parse a decimal literal (the historical entry point).
    pub fn from_str(text: &str, precision: u32) -> Result<Self, CalcError> {
        Number::from_str_radix(text, 10, precision)
    }

    pub fn precision(&self) -> u32 {
        self.precision
    }

    // ----- constants -------------------------------------------------------

    pub fn pi(precision: u32) -> Self {
        let precision = normalize_precision(precision);
        Number::wrap_real(precision, Float::with_val(precision, Constant::Pi))
    }

    pub fn tau(precision: u32) -> Self {
        let precision = normalize_precision(precision);
        let mut value = Float::with_val(precision, Constant::Pi);
        value *= Float::with_val(precision, 2u32);
        Number::wrap_real(precision, value)
    }

    pub fn e(precision: u32) -> Self {
        let precision = normalize_precision(precision);
        let value = Float::with_val(precision, 1u32).exp();
        Number::wrap_real(precision, value)
    }

    pub fn phi(precision: u32) -> Self {
        let precision = normalize_precision(precision);
        let sqrt5 = Float::with_val(precision, 5u32).sqrt();
        let mut value = Float::with_val(precision, 1u32);
        value += sqrt5;
        value /= Float::with_val(precision, 2u32);
        Number::wrap_real(precision, value)
    }

    // ----- components ------------------------------------------------------

    pub fn real_component(&self) -> Number {
        Number::wrap_real(self.precision, self.value.real().clone())
    }

    pub fn imaginary_component(&self) -> Number {
        Number::wrap_real(self.precision, self.value.imag().clone())
    }

    pub fn is_complex(&self) -> bool {
        !self.value.imag().is_zero()
    }

    pub fn conjugate(&self) -> Number {
        Number::wrap(self.precision, self.value.clone().conj())
    }

    pub fn arg(&self, unit: AngleUnit) -> Number {
        let angle = self.value.clone().arg();
        let result = self.radians_to_unit(angle.real().clone(), unit);
        // MPC returns -π for negative reals whose imaginary part is -0; Vala
        // normalises that to +π.
        if !self.is_complex() && self.is_negative() && result.is_negative() {
            return result.negate();
        }
        result
    }

    /// Complex exponential: cos(x) + i·sin(x), with x interpreted in `unit`.
    pub fn cis(&self, unit: AngleUnit) -> Number {
        let theta = self.to_radians_value(unit);
        let real = theta.clone().cos(AngleUnit::Radians).real_component();
        let imag = theta.sin(AngleUnit::Radians).real_component();
        Number::wrap_parts(
            self.precision,
            real.value.real().clone(),
            imag.value.real().clone(),
        )
    }

    // ----- predicates / conversions ---------------------------------------

    pub fn to_f64(&self) -> f64 {
        self.value.real().clone().to_f64()
    }

    pub fn to_complex_f64(&self) -> (f64, f64) {
        (
            self.value.real().clone().to_f64(),
            self.value.imag().clone().to_f64(),
        )
    }

    pub fn is_zero(&self) -> bool {
        self.value.real().is_zero() && self.value.imag().is_zero()
    }

    pub fn is_negative(&self) -> bool {
        self.value.imag().is_zero()
            && self.value.real().is_sign_negative()
            && !self.value.real().is_zero()
    }

    pub fn is_integer(&self) -> bool {
        self.value.imag().is_zero() && self.value.real().is_integer()
    }

    pub fn is_nan(&self) -> bool {
        self.value.real().is_nan() || self.value.imag().is_nan()
    }

    pub fn is_infinite(&self) -> bool {
        self.value.real().is_infinite() || self.value.imag().is_infinite()
    }

    pub fn is_finite(&self) -> bool {
        self.value.real().is_finite() && self.value.imag().is_finite()
    }

    pub fn to_integer(&self) -> Option<Integer> {
        if self.value.imag().is_zero() {
            self.value.real().clone().to_integer()
        } else {
            None
        }
    }

    fn to_integer_strict(&self, message: &str) -> Result<Integer, CalcError> {
        if !self.is_integer() {
            return Err(CalcError::Arithmetic(message.to_string()));
        }
        self.to_integer()
            .ok_or_else(|| CalcError::Arithmetic(message.to_string()))
    }

    fn to_u64_strict(&self, message: &str) -> Result<u64, CalcError> {
        let integer = self.to_integer_strict(message)?;
        integer
            .to_u64()
            .ok_or_else(|| CalcError::Arithmetic(message.to_string()))
    }

    fn to_u32_strict(&self, message: &str) -> Result<u32, CalcError> {
        let integer = self.to_integer_strict(message)?;
        integer
            .to_u32()
            .ok_or_else(|| CalcError::Arithmetic(message.to_string()))
    }

    fn number_from_integer(&self, integer: Integer) -> Number {
        Number::wrap_real(self.precision, Float::with_val(self.precision, integer))
    }

    // ----- arithmetic ------------------------------------------------------

    pub fn add(&self, other: &Number) -> Number {
        Number::wrap(self.precision, self.value.clone() + other.value.clone())
    }

    pub fn sub(&self, other: &Number) -> Number {
        Number::wrap(self.precision, self.value.clone() - other.value.clone())
    }

    pub fn mul(&self, other: &Number) -> Number {
        Number::wrap(self.precision, self.value.clone() * other.value.clone())
    }

    pub fn div(&self, other: &Number) -> Result<Number, CalcError> {
        if other.is_zero() {
            return Err(CalcError::Arithmetic("Division by zero".to_string()));
        }
        Ok(Number::wrap(
            self.precision,
            self.value.clone() / other.value.clone(),
        ))
    }

    pub fn divide_integer(&self, divisor: i64) -> Result<Number, CalcError> {
        if divisor == 0 {
            return Err(CalcError::Arithmetic("Division by zero".to_string()));
        }
        let precision = self.precision;
        let factor = Number::integer(precision, divisor);
        self.div(&factor)
    }

    pub fn negate(&self) -> Number {
        Number::wrap(self.precision, -self.value.clone())
    }

    pub fn abs(&self) -> Number {
        let magnitude = self.value.clone().abs();
        Number::wrap_real(self.precision, magnitude.real().clone())
    }

    pub fn signum(&self) -> Number {
        if self.is_zero() {
            return Number::integer(self.precision, 0);
        }
        let magnitude = self.value.clone().abs();
        Number::wrap(self.precision, self.value.clone() / magnitude)
    }

    pub fn floor(&self) -> Number {
        Number::wrap_real(self.precision, self.value.real().clone().floor())
    }

    pub fn ceil(&self) -> Number {
        Number::wrap_real(self.precision, self.value.real().clone().ceil())
    }

    pub fn round(&self) -> Number {
        Number::wrap_real(self.precision, self.value.real().clone().round())
    }

    pub fn trunc(&self) -> Number {
        Number::wrap_real(self.precision, self.value.real().clone().trunc())
    }

    pub fn fractional_part(&self) -> Number {
        Number::wrap_real(self.precision, self.value.real().clone().fract())
    }

    // ----- powers and roots ------------------------------------------------

    pub fn pow(
        &self,
        exponent: &Number,
        budget: &mut EvaluationBudget,
    ) -> Result<Number, CalcError> {
        budget.charge(1)?;
        if !exponent.is_complex() {
            if let Some(integer) = exponent.to_integer() {
                if let Some(magnitude) = integer.abs().to_u64() {
                    budget.check_power_exponent(magnitude)?;
                }
            }
        }
        Ok(Number::wrap(
            self.precision,
            self.value.clone().pow(exponent.value.clone()),
        ))
    }

    pub fn xpowy_integer(
        &self,
        exponent: i64,
        budget: &mut EvaluationBudget,
    ) -> Result<Number, CalcError> {
        let exponent_number = Number::integer(self.precision, exponent);
        self.pow(&exponent_number, budget)
    }

    pub fn sqrt(&self) -> Result<Number, CalcError> {
        let result = Number::wrap(self.precision, self.value.clone().sqrt());
        // MPC's branch cut puts the root of a negative real on the negative
        // imaginary axis; Vala (`mp_sqrt`) returns the principal branch with a
        // positive imaginary part. Normalise to match it.
        if result.is_complex()
            && result.real_component().is_zero()
            && result.imaginary_component().is_negative()
        {
            return Ok(Number::wrap_parts(
                self.precision,
                result.real_component().value.real().clone(),
                -result.imaginary_component().value.real().clone(),
            ));
        }
        Ok(result)
    }

    pub fn cbrt(&self) -> Number {
        if !self.is_complex() {
            let real = self.value.real().clone();
            let negative = real.is_sign_negative();
            let mut value = real.abs();
            value = value.pow(Float::with_val(self.precision, 1.0f64 / 3.0f64));
            if negative {
                value = -value;
            }
            return Number::wrap_real(self.precision, value);
        }
        let exponent = Number::integer(self.precision, 1).div(&Number::integer(self.precision, 3));
        match exponent {
            Ok(exponent) => Number::wrap(
                self.precision,
                self.value.clone().pow(exponent.value.clone()),
            ),
            Err(_) => self.clone(),
        }
    }

    pub fn root(&self, degree: i64, budget: &mut EvaluationBudget) -> Result<Number, CalcError> {
        if degree == 0 {
            return Err(CalcError::Arithmetic(
                "The zeroth root of a number is undefined".to_string(),
            ));
        }
        if degree < 0 {
            let positive = self.root(-degree, budget)?;
            return Number::integer(self.precision, 1).div(&positive);
        }
        budget.charge(1)?;
        if !self.is_complex() {
            if self.is_negative() && degree % 2 == 0 {
                let negative = Number::wrap_real(self.precision, self.value.real().clone());
                return negative.sqrt();
            }
            let negative = self.is_negative();
            let mut value = self.value.real().clone().abs();
            let exponent = Float::with_val(self.precision, 1.0f64 / (degree as f64));
            value = value.pow(exponent);
            if negative {
                value = -value;
            }
            return Ok(Number::wrap_real(self.precision, value));
        }
        let exponent =
            Number::integer(self.precision, 1).div(&Number::integer(self.precision, degree))?;
        self.pow(&exponent, budget)
    }

    pub fn factorial(&self, budget: &mut EvaluationBudget) -> Result<Number, CalcError> {
        let n = self.to_u64_strict("Factorial requires a non-negative integer")?;
        budget.check_factorial(n)?;
        let mut accumulator = Integer::from(1);
        let mut index: u64 = 2;
        while index <= n {
            budget.charge(1)?;
            accumulator *= index;
            index += 1;
        }
        Ok(self.number_from_integer(accumulator))
    }

    // ----- logarithms and exponentials ------------------------------------

    pub fn exp(&self) -> Number {
        Number::wrap(self.precision, self.value.clone().exp())
    }

    pub fn ln(&self) -> Result<Number, CalcError> {
        if self.is_zero() {
            return Err(CalcError::Arithmetic("Logarithm of zero".to_string()));
        }
        Ok(Number::wrap(self.precision, self.value.clone().ln()))
    }

    pub fn log10(&self) -> Result<Number, CalcError> {
        let numerator = self.ln()?;
        let denominator = Number::integer(self.precision, 10).ln()?;
        numerator.div(&denominator)
    }

    pub fn log(&self, base: &Number) -> Result<Number, CalcError> {
        let numerator = self.ln()?;
        let denominator = base.ln()?;
        numerator.div(&denominator)
    }

    // ----- trigonometry ----------------------------------------------------

    fn angle_factor(&self, unit: AngleUnit) -> Option<Number> {
        match unit {
            AngleUnit::Radians => None,
            AngleUnit::Degrees => Number::pi(self.precision)
                .div(&Number::integer(self.precision, 180))
                .ok(),
            AngleUnit::Gradians => Number::pi(self.precision)
                .div(&Number::integer(self.precision, 200))
                .ok(),
        }
    }

    fn to_radians_value(&self, unit: AngleUnit) -> Number {
        match self.angle_factor(unit) {
            Some(factor) => self.mul(&factor),
            None => self.clone(),
        }
    }

    fn radians_to_unit(&self, radians: Float, unit: AngleUnit) -> Number {
        let value = Number::wrap_real(self.precision, radians);
        match unit {
            AngleUnit::Radians => value,
            AngleUnit::Degrees => {
                let factor = Number::integer(self.precision, 180)
                    .div(&Number::pi(self.precision))
                    .unwrap_or_else(|_| Number::integer(self.precision, 1));
                value.mul(&factor)
            }
            AngleUnit::Gradians => {
                let factor = Number::integer(self.precision, 200)
                    .div(&Number::pi(self.precision))
                    .unwrap_or_else(|_| Number::integer(self.precision, 1));
                value.mul(&factor)
            }
        }
    }

    pub fn sin(&self, unit: AngleUnit) -> Number {
        Number::wrap(
            self.precision,
            self.to_radians_value(unit).value.clone().sin(),
        )
    }

    pub fn cos(&self, unit: AngleUnit) -> Number {
        Number::wrap(
            self.precision,
            self.to_radians_value(unit).value.clone().cos(),
        )
    }

    pub fn tan(&self, unit: AngleUnit) -> Number {
        Number::wrap(
            self.precision,
            self.to_radians_value(unit).value.clone().tan(),
        )
    }

    pub fn asin(&self, unit: AngleUnit) -> Number {
        let result = self.value.clone().asin();
        self.radians_to_unit(result.real().clone(), unit)
    }

    pub fn acos(&self, unit: AngleUnit) -> Number {
        let result = self.value.clone().acos();
        self.radians_to_unit(result.real().clone(), unit)
    }

    pub fn atan(&self, unit: AngleUnit) -> Number {
        let result = self.value.clone().atan();
        self.radians_to_unit(result.real().clone(), unit)
    }

    pub fn sinh(&self) -> Number {
        Number::wrap(self.precision, self.value.clone().sinh())
    }

    pub fn cosh(&self) -> Number {
        Number::wrap(self.precision, self.value.clone().cosh())
    }

    pub fn tanh(&self) -> Number {
        Number::wrap(self.precision, self.value.clone().tanh())
    }

    pub fn asinh(&self) -> Number {
        Number::wrap(self.precision, self.value.clone().asinh())
    }

    pub fn acosh(&self) -> Number {
        Number::wrap(self.precision, self.value.clone().acosh())
    }

    pub fn atanh(&self) -> Number {
        Number::wrap(self.precision, self.value.clone().atanh())
    }

    // ----- integer / programming operations -------------------------------

    /// Bit mask covering `wordlen` bits, i.e. `2^wordlen - 1`.
    fn word_mask(precision: u32, wordlen: u32) -> Integer {
        let mut mask = Integer::from(1);
        mask <<= wordlen;
        mask -= Integer::from(1);
        let _ = precision;
        mask
    }

    /// Reinterpret `value` as a signed two's complement integer of `wordlen`
    /// bits, matching Vala's `Number` word-size semantics.
    fn wrap_to_word(precision: u32, value: Integer, wordlen: u32) -> Number {
        let mask = Self::word_mask(precision, wordlen);
        let masked = value & mask.clone();
        let sign_bit = Integer::from(1) << (wordlen - 1);
        let wrapped = if masked >= sign_bit {
            masked - (mask + Integer::from(1))
        } else {
            masked
        };
        Number::wrap_real(precision, Float::with_val(precision, wrapped))
    }

    pub fn modulus_divide(&self, other: &Number) -> Result<Number, CalcError> {
        if other.is_zero() {
            return Err(CalcError::Arithmetic("Modulo by zero".to_string()));
        }
        if self.is_integer() && other.is_integer() {
            if let (Some(left), Some(right)) = (self.to_integer(), other.to_integer()) {
                // Floor modulo: the result takes the sign of the divisor, as in
                // `lib/number.vala` (`mp_modulus_divide`).
                let mut result = left.clone() % right.clone();
                if !result.is_zero() && result.is_negative() != right.is_negative() {
                    result += right;
                }
                return Ok(self.number_from_integer(result));
            }
        }
        let left = self.value.real().clone();
        let right = other.value.real().clone();
        let quotient = (left.clone() / right.clone()).floor();
        let remainder = left - right * quotient;
        Ok(Number::wrap_real(self.precision, remainder))
    }

    pub fn modular_exponentiation(
        &self,
        exponent: &Number,
        modulus: &Number,
        budget: &mut EvaluationBudget,
    ) -> Result<Number, CalcError> {
        if exponent.is_negative() {
            return Err(CalcError::Arithmetic(
                "Negative exponent in modular exponentiation".to_string(),
            ));
        }
        let base = self.to_integer_strict("Modular exponentiation requires integers")?;
        let mut exponent =
            exponent.to_integer_strict("Modular exponentiation requires integers")?;
        let modulus = modulus.to_integer_strict("Modular exponentiation requires integers")?;
        if modulus.is_zero() {
            return Err(CalcError::Arithmetic("Modulo by zero".to_string()));
        }

        let mut result = Integer::from(1);
        let mut base = base.clone() % modulus.clone();
        let zero = Integer::from(0);
        while base < zero {
            base += &modulus;
        }
        while exponent > zero {
            budget.charge(1)?;
            if exponent.is_odd() {
                result = (result * base.clone()) % modulus.clone();
            }
            base = (base.clone() * base) % modulus.clone();
            exponent >>= 1u32;
        }
        Ok(self.number_from_integer(result))
    }

    pub fn and_op(
        &self,
        other: &Number,
        _wordlen: u32,
        budget: &mut EvaluationBudget,
    ) -> Result<Number, CalcError> {
        budget.charge(1)?;
        let left = self.to_integer_strict("Bitwise operations require integers")?;
        let right = other.to_integer_strict("Bitwise operations require integers")?;
        // Vala's `and`/`or`/`xor` pass wordlen = 0: no masking, unsigned result.
        Ok(Number::wrap_real(
            self.precision,
            Float::with_val(self.precision, left & right),
        ))
    }

    pub fn or_op(
        &self,
        other: &Number,
        _wordlen: u32,
        budget: &mut EvaluationBudget,
    ) -> Result<Number, CalcError> {
        budget.charge(1)?;
        let left = self.to_integer_strict("Bitwise operations require integers")?;
        let right = other.to_integer_strict("Bitwise operations require integers")?;
        // Vala's `and`/`or`/`xor` pass wordlen = 0: no masking, unsigned result.
        Ok(Number::wrap_real(
            self.precision,
            Float::with_val(self.precision, left | right),
        ))
    }

    pub fn xor_op(
        &self,
        other: &Number,
        _wordlen: u32,
        budget: &mut EvaluationBudget,
    ) -> Result<Number, CalcError> {
        budget.charge(1)?;
        let left = self.to_integer_strict("Bitwise operations require integers")?;
        let right = other.to_integer_strict("Bitwise operations require integers")?;
        // Vala's `and`/`or`/`xor` pass wordlen = 0: no masking, unsigned result.
        Ok(Number::wrap_real(
            self.precision,
            Float::with_val(self.precision, left ^ right),
        ))
    }

    pub fn nand_op(
        &self,
        other: &Number,
        wordlen: u32,
        budget: &mut EvaluationBudget,
    ) -> Result<Number, CalcError> {
        budget.charge(1)?;
        let left = self.to_integer_strict("Bitwise operations require integers")?;
        let right = other.to_integer_strict("Bitwise operations require integers")?;
        Ok(Self::wrap_to_word(self.precision, !(left & right), wordlen))
    }

    pub fn nor_op(
        &self,
        other: &Number,
        wordlen: u32,
        budget: &mut EvaluationBudget,
    ) -> Result<Number, CalcError> {
        budget.charge(1)?;
        let left = self.to_integer_strict("Bitwise operations require integers")?;
        let right = other.to_integer_strict("Bitwise operations require integers")?;
        Ok(Self::wrap_to_word(self.precision, !(left | right), wordlen))
    }

    pub fn xnor_op(
        &self,
        other: &Number,
        wordlen: u32,
        budget: &mut EvaluationBudget,
    ) -> Result<Number, CalcError> {
        budget.charge(1)?;
        let left = self.to_integer_strict("Bitwise operations require integers")?;
        let right = other.to_integer_strict("Bitwise operations require integers")?;
        Ok(Self::wrap_to_word(self.precision, !(left ^ right), wordlen))
    }

    pub fn not_op(&self, wordlen: u32, budget: &mut EvaluationBudget) -> Result<Number, CalcError> {
        budget.charge(1)?;
        let value = self.to_integer_strict("Bitwise NOT requires an integer")?;
        // Vala builds the result from a hex string, so the complement is an
        // unsigned value of `wordlen` bits, not a signed two's complement.
        let mask = Self::word_mask(self.precision, wordlen);
        Ok(Number::wrap_real(
            self.precision,
            Float::with_val(self.precision, (!value) & mask),
        ))
    }

    pub fn left_shift(
        &self,
        other: &Number,
        _wordlen: u32,
        budget: &mut EvaluationBudget,
    ) -> Result<Number, CalcError> {
        budget.charge(1)?;
        let value = self.to_integer_strict("Shift requires integers")?;
        let shift = other.to_u32_strict("Shift requires a non-negative integer")?;
        budget.charge(shift as u64)?;
        // Vala does not mask shifts: `1 ≪ 35` overflows the word size.
        Ok(Number::wrap_real(
            self.precision,
            Float::with_val(self.precision, value << shift),
        ))
    }

    pub fn right_shift(
        &self,
        other: &Number,
        _wordlen: u32,
        budget: &mut EvaluationBudget,
    ) -> Result<Number, CalcError> {
        budget.charge(1)?;
        let value = self.to_integer_strict("Shift requires integers")?;
        let shift = other.to_u32_strict("Shift requires a non-negative integer")?;
        budget.charge(shift as u64)?;
        Ok(Number::wrap_real(
            self.precision,
            Float::with_val(self.precision, value >> shift),
        ))
    }

    pub fn unsigned_right_shift(
        &self,
        other: &Number,
        wordlen: u32,
        budget: &mut EvaluationBudget,
    ) -> Result<Number, CalcError> {
        budget.charge(1)?;
        let value = self.to_integer_strict("Shift requires integers")?;
        let shift = other.to_u32_strict("Shift requires a non-negative integer")?;
        budget.charge(shift as u64)?;
        let mask = Self::word_mask(self.precision, wordlen);
        let unsigned = value & mask;
        let _ = wordlen;
        Ok(Number::wrap_real(
            self.precision,
            Float::with_val(self.precision, unsigned >> shift),
        ))
    }

    pub fn gcd(left: &Number, right: &Number) -> Result<Number, CalcError> {
        let a = left.to_integer_strict("gcd requires integers")?;
        let b = right.to_integer_strict("gcd requires integers")?;
        let result = Self::gcd_integer(a, b);
        Ok(left.number_from_integer(result))
    }

    pub fn lcm(left: &Number, right: &Number) -> Result<Number, CalcError> {
        let a = left.to_integer_strict("lcm requires integers")?;
        let b = right.to_integer_strict("lcm requires integers")?;
        if a.is_zero() || b.is_zero() {
            return Ok(Number::integer(left.precision, 0));
        }
        let gcd = Self::gcd_integer(a.clone(), b.clone());
        let result = (a / gcd * b).abs();
        Ok(left.number_from_integer(result))
    }

    fn gcd_integer(mut a: Integer, mut b: Integer) -> Integer {
        while !b.is_zero() {
            let remainder = a.clone() % b.clone();
            a = b;
            b = remainder;
        }
        a.abs()
    }

    pub fn ncr(n: &Number, r: &Number, budget: &mut EvaluationBudget) -> Result<Number, CalcError> {
        let n = n.to_u64_strict("Combination requires non-negative integers")?;
        let r = r.to_u64_strict("Combination requires non-negative integers")?;
        if r > n {
            return Ok(Number::from_i64(0));
        }
        let r = r.min(n - r);
        let mut numerator = Integer::from(1);
        let mut denominator = Integer::from(1);
        let mut index: u64 = 0;
        while index < r {
            budget.charge(1)?;
            numerator *= n - index;
            denominator *= index + 1;
            index += 1;
        }
        Ok(Number::from_i64(0).number_from_integer(numerator / denominator))
    }

    pub fn npr(n: &Number, r: &Number, budget: &mut EvaluationBudget) -> Result<Number, CalcError> {
        let n = n.to_u64_strict("Permutation requires non-negative integers")?;
        let r = r.to_u64_strict("Permutation requires non-negative integers")?;
        if r > n {
            return Ok(Number::from_i64(0));
        }
        let mut result = Integer::from(1);
        let mut index: u64 = 0;
        while index < r {
            budget.charge(1)?;
            result *= n - index;
            index += 1;
        }
        Ok(Number::from_i64(0).number_from_integer(result))
    }

    pub fn equals(&self, other: &Number) -> bool {
        self.value == other.value
    }

    /// Two's complement of the low `wordlen` bits.
    pub fn twos(&self, wordlen: u32, budget: &mut EvaluationBudget) -> Result<Number, CalcError> {
        let value = self.to_integer_strict("Two’s complement requires an integer")?;
        budget.charge(1)?;
        let mask = Self::word_mask(self.precision, wordlen);
        let modulus = mask.clone() + Integer::from(1);
        let masked = value & mask;
        Ok(Number::wrap_real(
            self.precision,
            Float::with_val(self.precision, modulus - masked),
        ))
    }

    /// Byte-swap the low bits depending on the magnitude of the value.
    pub fn bswap(&self, budget: &mut EvaluationBudget) -> Result<Number, CalcError> {
        let value = self.to_u64_strict("Byte swap requires a non-negative integer")?;
        budget.charge(1)?;
        let bytes = if value <= 0xff {
            1
        } else if value <= 0xffff {
            2
        } else if value <= 0xffff_ffff {
            4
        } else {
            8
        };
        let mut swapped: u64 = 0;
        for index in 0..bytes {
            swapped |= ((value >> (index * 8)) & 0xff) << ((bytes - 1 - index) * 8);
        }
        Ok(Number::from_u64(swapped))
    }

    // ----- display ---------------------------------------------------------

    /// Render with the default serializer. `Display` delegates here, so the
    /// inherent `to_string` would shadow the trait method and is omitted.
    pub fn display_string(&self) -> String {
        crate::format::Serializer::default().to_string(self)
    }
}

impl PartialEq for Number {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl PartialOrd for Number {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self.is_complex() || other.is_complex() {
            return None;
        }
        self.value.real().partial_cmp(other.value.real())
    }
}

/// Split a literal carrying a subdigit base suffix, e.g. `1010₂` or `2₁₀`.
///
/// Returns `(digits, radix)` when the literal ends in a run of subscript digits
/// that names a valid base (2, 8, 10 or 16).
fn split_subdigit_base(text: &str) -> Option<(&str, u32)> {
    let mut digits_end = text.len();
    let mut base_value = String::new();

    for (offset, character) in text.char_indices().rev() {
        match subdigit_value(character) {
            Some(digit) => {
                base_value.insert(0, char::from_digit(digit, 10).unwrap_or('?'));
                digits_end = offset;
            }
            None => break,
        }
    }

    if base_value.is_empty() || digits_end == text.len() {
        return None;
    }
    let radix = base_value.parse::<u32>().ok()?;
    if !matches!(radix, 2 | 8 | 10 | 16) {
        return None;
    }
    Some((&text[..digits_end], radix))
}

fn subdigit_value(character: char) -> Option<u32> {
    let digit = match character {
        '₀' => 0,
        '₁' => 1,
        '₂' => 2,
        '₃' => 3,
        '₄' => 4,
        '₅' => 5,
        '₆' => 6,
        '₇' => 7,
        '₈' => 8,
        '₉' => 9,
        _ => return None,
    };
    Some(digit)
}

impl std::fmt::Display for Number {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.display_string())
    }
}
