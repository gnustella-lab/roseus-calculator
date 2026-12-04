use crate::budget::EvaluationBudget;
use crate::error::CalcError;
use crate::number::Number;

pub fn is_financial(name: &str) -> bool {
    matches!(
        name,
        "ctrm" | "ddb" | "fv" | "gpm" | "pmt" | "pv" | "rate" | "sln" | "syd" | "term"
    )
}

fn argument<'a>(name: &str, args: &'a [Number], index: usize) -> Result<&'a Number, CalcError> {
    args.get(index).ok_or_else(|| {
        CalcError::UnknownFunction(format!("Function “{name}” is missing arguments"))
    })
}

fn one(precision: u32) -> Number {
    Number::integer(precision, 1)
}

pub fn call(
    name: &str,
    args: &[Number],
    budget: &mut EvaluationBudget,
) -> Result<Number, CalcError> {
    let precision = args
        .first()
        .map(|value| value.precision())
        .unwrap_or(crate::number::DEFAULT_PRECISION);

    match name {
        "ctrm" => {
            let pint = argument(name, args, 0)?;
            let fv = argument(name, args, 1)?;
            let pv = argument(name, args, 2)?;
            let t1 = fv.div(pv)?;
            let t2 = t1.ln()?;
            let t3 = pint.add(&one(precision));
            let t4 = t3.ln()?;
            t2.div(&t4)
        }
        "ddb" => {
            let cost = argument(name, args, 0)?;
            let life = argument(name, args, 1)?;
            let period = argument(name, args, 2)?;
            let periods = period
                .to_integer()
                .and_then(|value| value.to_i64())
                .ok_or_else(|| {
                    CalcError::Arithmetic("The number of periods must be an integer".to_string())
                })?;
            if periods < 0 {
                return Err(CalcError::Arithmetic(
                    "The number of periods must be positive".to_string(),
                ));
            }
            let mut value = Number::integer(precision, 0);
            let mut book = Number::integer(precision, 0);
            for _ in 0..periods {
                budget.charge(1)?;
                let remaining = cost.sub(&book);
                let doubled = remaining.mul(&Number::integer(precision, 2));
                value = doubled.div(life)?;
                book = book.add(&value);
            }
            Ok(value)
        }
        "fv" => {
            let pmt = argument(name, args, 0)?;
            let pint = argument(name, args, 1)?;
            let n = argument(name, args, 2)?;
            let t1 = pint.add(&one(precision));
            let t2 = t1.pow(n, budget)?;
            let t3 = t2.sub(&one(precision));
            let t4 = pmt.mul(&t3);
            t4.div(pint)
        }
        "gpm" => {
            let cost = argument(name, args, 0)?;
            let margin = argument(name, args, 1)?;
            let t2 = one(precision).sub(margin);
            cost.div(&t2)
        }
        "pmt" => {
            let principal = argument(name, args, 0)?;
            let pint = argument(name, args, 1)?;
            let n = argument(name, args, 2)?;
            let t1 = pint.add(&one(precision));
            let t2 = n.negate();
            let t3 = t1.pow(&t2, budget)?;
            let t4 = t3.negate();
            let t1 = t4.add(&one(precision));
            let t2 = pint.div(&t1)?;
            Ok(principal.mul(&t2))
        }
        "pv" => {
            let pmt = argument(name, args, 0)?;
            let pint = argument(name, args, 1)?;
            let n = argument(name, args, 2)?;
            let t1 = pint.add(&one(precision));
            let t2 = n.negate();
            let t3 = t1.pow(&t2, budget)?;
            let t4 = t3.negate();
            let t1 = t4.add(&one(precision));
            let t2 = t1.div(pint)?;
            Ok(pmt.mul(&t2))
        }
        "rate" => {
            let fv = argument(name, args, 0)?;
            let pv = argument(name, args, 1)?;
            let n = argument(name, args, 2)?;
            let t1 = fv.div(pv)?;
            let t3 = one(precision).div(n)?;
            let t4 = t1.pow(&t3, budget)?;
            Ok(t4.add(&Number::integer(precision, -1)))
        }
        "sln" => {
            let cost = argument(name, args, 0)?;
            let salvage = argument(name, args, 1)?;
            let life = argument(name, args, 2)?;
            let t1 = cost.sub(salvage);
            t1.div(life)
        }
        "syd" => {
            let cost = argument(name, args, 0)?;
            let salvage = argument(name, args, 1)?;
            let life = argument(name, args, 2)?;
            let period = argument(name, args, 3)?;
            let t3 = life.sub(period).add(&one(precision));
            let t2 = life.add(&one(precision));
            let t4 = life.mul(&t2);
            let t1 = t4.div(&Number::integer(precision, 2))?;
            let t2 = t3.div(&t1)?;
            let t1 = cost.sub(salvage);
            Ok(t1.mul(&t2))
        }
        "term" => {
            let pmt = argument(name, args, 0)?;
            let fv = argument(name, args, 1)?;
            let pint = argument(name, args, 2)?;
            let t1 = pint.add(&one(precision));
            let t2 = t1.ln()?;
            let t1 = fv.mul(pint);
            let t3 = t1.div(pmt)?;
            let t4 = t3.add(&one(precision));
            let t1 = t4.ln()?;
            t1.div(&t2)
        }
        _ => Err(CalcError::UnknownFunction(name.to_string())),
    }
}
