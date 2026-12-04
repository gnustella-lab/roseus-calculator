use gcalc_core::{AngleUnit, Calculator};

fn eval(expression: &str) -> f64 {
    Calculator::new()
        .eval(expression)
        .unwrap_or_else(|error| panic!("{expression} failed: {error}"))
        .to_f64()
}

fn approx(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn arithmetic_precedence() {
    approx(eval("1+2*3"), 7.0);
    approx(eval("(1+2)*3"), 9.0);
    approx(eval("10-2-3"), 5.0);
    approx(eval("10/4"), 2.5);
    approx(eval("1÷3×3"), 1.0);
}

#[test]
fn power_is_right_associative() {
    approx(eval("2^3^2"), 512.0);
}

#[test]
fn unary_minus_interacts_with_power() {
    approx(eval("-2^2"), -4.0);
    approx(eval("(-2)^2"), 4.0);
}

#[test]
fn postfix_operators() {
    approx(eval("5!"), 120.0);
    approx(eval("50%"), 0.5);
    approx(eval("2³"), 8.0);
}

#[test]
fn implicit_multiplication() {
    approx(eval("2(3+4)"), 14.0);
    approx(eval("(1+1)(2+2)"), 8.0);
    approx(eval("2pi"), std::f64::consts::TAU);
}

#[test]
fn built_in_functions() {
    approx(eval("sqrt(16)"), 4.0);
    approx(eval("abs(-3)"), 3.0);
    approx(eval("log(8;2)"), 3.0);
    approx(eval("gcd(12;18)"), 6.0);
    approx(eval("lcm(4;6)"), 12.0);
    approx(eval("ncr(5;2)"), 10.0);
    approx(eval("npr(5;2)"), 20.0);
    approx(eval("mod(17;5)"), 2.0);
    approx(eval("max(3;9;4)"), 9.0);
    approx(eval("median(1;9;5)"), 5.0);
}

#[test]
fn constants() {
    approx(eval("pi"), std::f64::consts::PI);
    approx(eval("e"), std::f64::consts::E);
}

#[test]
fn angle_units() {
    let mut calculator = Calculator::new();
    calculator.angle = AngleUnit::Degrees;
    approx(calculator.eval("sin(30)").unwrap().to_f64(), 0.5);
    approx(calculator.eval("cos(60)").unwrap().to_f64(), 0.5);

    let mut radians = Calculator::new();
    radians.angle = AngleUnit::Radians;
    approx(radians.eval("sin(pi/2)").unwrap().to_f64(), 1.0);
}

#[test]
fn base_literals() {
    approx(eval("0xFF"), 255.0);
    approx(eval("0b1010"), 10.0);
    approx(eval("0o17"), 15.0);
}

#[test]
fn variables_and_assignment() {
    let mut calculator = Calculator::new();
    approx(calculator.eval("x=5").unwrap().to_f64(), 5.0);
    approx(calculator.eval("x+1").unwrap().to_f64(), 6.0);
    calculator.set_variable("y", gcalc_core::Number::from_i64(3));
    approx(calculator.eval("y*x").unwrap().to_f64(), 15.0);
}

#[test]
fn division_by_zero_is_an_error() {
    assert!(Calculator::new().eval("1/0").is_err());
}

#[test]
fn unknown_variable_is_an_error() {
    assert!(Calculator::new().eval("foo").is_err());
}

#[test]
fn malformed_input_is_an_error() {
    assert!(Calculator::new().eval("2+").is_err());
    assert!(Calculator::new().eval("(1+2").is_err());
    assert!(Calculator::new().eval("").is_err());
}
