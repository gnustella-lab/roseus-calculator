//! Conformance against the upstream GNOME Calculator suite.
//!
//! `legacy/test-equation.vala` is the original engine's test suite, kept so the
//! parity figure in the README is reproducible. This test evaluates every active
//! case with the Rust engine and reports the pass rate.
//!
//! Run with `--nocapture` to see the failing cases and the summary:
//!
//! ```sh
//! cargo test -p gcalc-core --test conformance -- --nocapture
//! ```

use std::process::Command;

use gcalc_core::{AngleUnit, Calculator, DisplayFormat, Serializer};

#[derive(Debug)]
struct Case {
    expression: String,
    expected: String,
    expected_error: String,
    number_base: u32,
    wordlen: u32,
    angle_units: String,
    conversions: bool,
    variables: bool,
}

/// Extract the active cases from the legacy suite with the helper script, so the
/// parsing rules live in one place.
fn load_cases() -> Vec<Case> {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let script = format!("{manifest}/tools/legacy-cases.py");
    let output = Command::new("python3")
        .arg(&script)
        .arg("--tsv")
        .output()
        .expect("run tools/legacy-cases.py");
    assert!(
        output.status.success(),
        "legacy-cases.py failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            assert!(fields.len() >= 9, "malformed TSV row: {line}");
            Case {
                expression: fields[0].to_string(),
                expected: fields[1].to_string(),
                expected_error: fields[2].to_string(),
                number_base: fields[3].parse().unwrap_or(10),
                wordlen: fields[4].parse().unwrap_or(32),
                angle_units: fields[5].to_string(),
                conversions: fields[6] == "1",
                variables: fields[7] == "1",
            }
        })
        .collect()
}

fn angle(unit: &str) -> AngleUnit {
    match unit {
        "DEGREES" => AngleUnit::Degrees,
        "GRADIANS" => AngleUnit::Gradians,
        _ => AngleUnit::Radians,
    }
}

fn run_case(calculator: &mut Calculator, case: &Case) -> (bool, String) {
    calculator.angle = angle(&case.angle_units);
    calculator.wordlen = case.wordlen;
    calculator.number_base = case.number_base;

    // The Vala suite shares one `FunctionManager` singleton, so user-defined
    // functions persist between cases; the calculator is therefore reused. Only
    // the variables are reset, which is what the suite's `variable_is_defined`
    // override does.
    calculator.variables.clear();
    // The suite only resolves units and currencies when conversions are enabled;
    // the engine always has them, so the flag is recorded but does not change the
    // evaluation. Keeping the field read makes that explicit.
    let _ = case.conversions;
    if case.variables {
        calculator.set_variable("x", gcalc_core::Number::from_i64(2));
        calculator.set_variable("y", gcalc_core::Number::from_i64(3));
    }

    match calculator.eval(&case.expression) {
        Ok(value) => {
            let serializer = Serializer::new(DisplayFormat::Fixed, case.number_base, 9);
            let rendered = serializer.to_string(&value);
            let ok = case.expected_error == "0" && rendered == case.expected;
            let detail = if case.expected_error == "0" {
                format!("got {rendered:?}, want {:?}", case.expected)
            } else {
                format!("got value {rendered:?}, want error {}", case.expected_error)
            };
            (ok, detail)
        }
        Err(error) => {
            let produced = format!("{error:?}");
            // The upstream engine distinguishes INVALID (malformed input) from MP
            // (an arithmetic failure, e.g. log(0)). Collapsing the two would flatter
            // the number, so each expected code is checked against what it means.
            let matched = match case.expected_error.as_str() {
                "0" => false,
                "ErrorCode.UNKNOWN_VARIABLE" => produced.contains("UnknownVariable"),
                "ErrorCode.UNKNOWN_FUNCTION" => produced.contains("UnknownFunction"),
                "ErrorCode.UNKNOWN_CONVERSION" => produced.contains("UnknownConversion"),
                "ErrorCode.UNKNOWN_UNIT" => produced.contains("UnknownUnit"),
                "ErrorCode.UNKNOWN_RATE" => produced.contains("UnknownRate"),
                "ErrorCode.INVALID" => produced.contains("Invalid"),
                "ErrorCode.MP" => {
                    produced.contains("Arithmetic")
                        || produced.contains("TimedOut")
                        || produced.contains("ResourceLimit")
                }
                _ => false,
            };
            let detail = if matched {
                format!("error {produced}, want {}", case.expected_error)
            } else {
                format!("error {produced}, want {:?}", case.expected)
            };
            (matched, detail)
        }
    }
}

#[test]
fn legacy_suite_parity() {
    let cases = load_cases();
    assert!(
        cases.len() > 500,
        "expected the full legacy suite, got {} cases",
        cases.len()
    );

    let mut passed = 0usize;
    let mut failures: Vec<String> = Vec::new();
    let mut calculator = Calculator::new();

    for case in &cases {
        let (ok, detail) = run_case(&mut calculator, case);
        if ok {
            passed += 1;
        } else if failures.len() < 200 {
            failures.push(format!("{:?} -> {detail}", case.expression));
        }
    }

    let total = cases.len();
    let rate = 100.0 * passed as f64 / total as f64;
    println!("legacy suite: {passed}/{total} passing ({rate:.1}%)");
    if !failures.is_empty() {
        println!("\nfirst failures:");
        for failure in &failures {
            println!("  {failure}");
        }
        println!("\n{} cases still differ", total - passed);
    }

    // Guard against silent regressions: the number here is the floor this port
    // has already reached. Raise it as parity improves, never lower it.
    const FLOOR: usize = 426;
    assert!(
        passed >= FLOOR,
        "parity regressed: {passed}/{total}, floor is {FLOOR}"
    );
}
