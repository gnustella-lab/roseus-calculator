use crate::budget::EvaluationBudget;
use crate::error::CalcError;
use crate::number::{AngleUnit, Number};

pub fn is_function(name: &str) -> bool {
    matches!(
        name,
        "sin"
            | "cos"
            | "tan"
            | "asin"
            | "acos"
            | "atan"
            | "sinh"
            | "cosh"
            | "tanh"
            | "asinh"
            | "acosh"
            | "atanh"
            | "sqrt"
            | "cbrt"
            | "ln"
            | "log"
            | "exp"
            | "abs"
            | "sgn"
            | "round"
            | "floor"
            | "ceil"
            | "int"
            | "frac"
            | "mod"
            | "modexp"
            | "sum"
            | "sumsq"
            | "average"
            | "median"
            | "min"
            | "max"
            | "stdev"
            | "stdevp"
            | "var"
            | "varp"
            | "ncr"
            | "npr"
            | "gcd"
            | "lcm"
            | "cmp"
            | "arg"
            | "conj"
            | "re"
            | "im"
            | "cis"
            | "twos"
            | "bswap"
    )
}

fn argument<'a>(name: &str, args: &'a [Number], index: usize) -> Result<&'a Number, CalcError> {
    args.get(index).ok_or_else(|| {
        CalcError::UnknownFunction(format!("Function “{name}” is missing arguments"))
    })
}

pub fn call(
    name: &str,
    args: &[Number],
    angle: AngleUnit,
    budget: &mut EvaluationBudget,
    precision: u32,
    wordlen: u32,
) -> Result<Number, CalcError> {
    let first = || argument(name, args, 0);

    match name {
        "sin" => Ok(first()?.sin(angle)),
        "cos" => Ok(first()?.cos(angle)),
        "tan" => Ok(first()?.tan(angle)),
        "asin" => Ok(first()?.asin(angle)),
        "acos" => Ok(first()?.acos(angle)),
        "atan" => Ok(first()?.atan(angle)),
        "sinh" => Ok(first()?.sinh()),
        "cosh" => Ok(first()?.cosh()),
        "tanh" => Ok(first()?.tanh()),
        "asinh" => Ok(first()?.asinh()),
        "acosh" => Ok(first()?.acosh()),
        "atanh" => Ok(first()?.atanh()),
        "sqrt" => first()?.sqrt(),
        "cbrt" => Ok(first()?.cbrt()),
        "ln" => first()?.ln(),
        "log" => {
            if args.len() >= 2 {
                first()?.log(argument(name, args, 1)?)
            } else {
                first()?.log10()
            }
        }
        "exp" => Ok(first()?.exp()),
        "abs" => Ok(first()?.abs()),
        "sgn" => Ok(first()?.signum()),
        "round" => Ok(first()?.round()),
        "floor" => Ok(first()?.floor()),
        "ceil" => Ok(first()?.ceil()),
        "int" => Ok(first()?.trunc()),
        "frac" => Ok(first()?.fractional_part()),
        "mod" => {
            if args.len() < 2 {
                return Err(CalcError::UnknownFunction(
                    "Function “mod” requires two arguments".to_string(),
                ));
            }
            first()?.modulus_divide(argument(name, args, 1)?)
        }
        "modexp" => {
            if args.len() < 3 {
                return Err(CalcError::UnknownFunction(
                    "Function “modexp” requires three arguments".to_string(),
                ));
            }
            first()?.modular_exponentiation(
                argument(name, args, 1)?,
                argument(name, args, 2)?,
                budget,
            )
        }
        "gcd" => {
            let mut result = first()?.clone();
            for value in args.iter().skip(1) {
                result = Number::gcd(&result, value)?;
            }
            Ok(result)
        }
        "lcm" => {
            let mut result = first()?.clone();
            for value in args.iter().skip(1) {
                result = Number::lcm(&result, value)?;
            }
            Ok(result)
        }
        "ncr" => {
            if args.len() < 2 {
                return Err(CalcError::UnknownFunction(
                    "Function “ncr” requires two arguments".to_string(),
                ));
            }
            Number::ncr(first()?, argument(name, args, 1)?, budget)
        }
        "npr" => {
            if args.len() < 2 {
                return Err(CalcError::UnknownFunction(
                    "Function “npr” requires two arguments".to_string(),
                ));
            }
            Number::npr(first()?, argument(name, args, 1)?, budget)
        }
        "cmp" => {
            if args.len() < 2 {
                return Err(CalcError::UnknownFunction(
                    "Function “cmp” requires two arguments".to_string(),
                ));
            }
            let equal = first()?.equals(argument(name, args, 1)?);
            Ok(Number::integer(precision, if equal { 1 } else { 0 }))
        }
        "sum" => Ok(sum(args)),
        "sumsq" => Ok(sum_of_squares(args)),
        "average" => {
            if args.is_empty() {
                return Err(CalcError::UnknownFunction(
                    "Function “average” is missing arguments".to_string(),
                ));
            }
            sum(args).divide_integer(args.len() as i64)
        }
        "median" => median(args),
        "min" => extreme(args, false),
        "max" => extreme(args, true),
        "var" => variance(args, false, precision),
        "varp" => variance(args, true, precision),
        "stdev" => Ok(variance(args, false, precision)?.sqrt()?),
        "stdevp" => Ok(variance(args, true, precision)?.sqrt()?),
        "arg" => Ok(first()?.arg(angle)),
        "conj" => Ok(first()?.conjugate()),
        "re" => Ok(first()?.real_component()),
        "im" => Ok(first()?.imaginary_component()),
        "cis" => Ok(first()?.cis(angle)),
        "twos" => first()?.twos(wordlen, budget),
        "bswap" => first()?.bswap(budget),
        _ => Err(CalcError::UnknownFunction(name.to_string())),
    }
}

fn sum(args: &[Number]) -> Number {
    let mut total = Number::integer(precision_of(args), 0);
    for value in args {
        total = total.add(value);
    }
    total
}

fn sum_of_squares(args: &[Number]) -> Number {
    let mut total = Number::integer(precision_of(args), 0);
    for value in args {
        total = total.add(&value.mul(value));
    }
    total
}

fn precision_of(args: &[Number]) -> u32 {
    args.first()
        .map(|value| value.precision())
        .unwrap_or(crate::number::DEFAULT_PRECISION)
}

fn median(args: &[Number]) -> Result<Number, CalcError> {
    if args.is_empty() {
        return Err(CalcError::UnknownFunction(
            "Function “median” is missing arguments".to_string(),
        ));
    }
    let mut values: Vec<Number> = args.to_vec();
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        Ok(values[middle].clone())
    } else {
        let left = &values[middle - 1];
        let right = &values[middle];
        left.add(right).divide_integer(2)
    }
}

fn extreme(args: &[Number], maximum: bool) -> Result<Number, CalcError> {
    let mut iter = args.iter();
    let first = iter
        .next()
        .ok_or_else(|| CalcError::UnknownFunction("Function is missing arguments".to_string()))?;
    let mut result = (*first).clone();
    for value in iter {
        let replace = if maximum {
            value.partial_cmp(&result) == Some(std::cmp::Ordering::Greater)
        } else {
            value.partial_cmp(&result) == Some(std::cmp::Ordering::Less)
        };
        if replace {
            result = value.clone();
        }
    }
    Ok(result)
}

fn variance(args: &[Number], population: bool, precision: u32) -> Result<Number, CalcError> {
    if args.is_empty() {
        return Err(CalcError::UnknownFunction(
            "Function is missing arguments".to_string(),
        ));
    }
    let count = args.len() as i64;
    let mean = sum(args).divide_integer(count)?;
    let mut accumulator = Number::integer(precision, 0);
    for value in args {
        let deviation = value.sub(&mean);
        accumulator = accumulator.add(&deviation.mul(&deviation));
    }
    let denominator = if population { count } else { count - 1 };
    if denominator <= 0 {
        return Err(CalcError::Arithmetic(
            "Variance requires at least two values".to_string(),
        ));
    }
    accumulator.divide_integer(denominator)
}
