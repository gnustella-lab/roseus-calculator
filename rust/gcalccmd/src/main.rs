//! `gcalccmd` — command-line calculator front end.

use std::io::{self, BufRead, Write};

use gcalc_core::{AngleUnit, Calculator, DisplayFormat, Serializer};

fn evaluate(expression: &str, angle: AngleUnit) -> Result<String, String> {
    let mut calculator = Calculator::new();
    calculator.angle = angle;
    match calculator.eval(expression) {
        Ok(value) => {
            let serializer = Serializer::new(DisplayFormat::Automatic, 10, 9);
            Ok(serializer.to_string(&value))
        }
        Err(error) => Err(error.to_string()),
    }
}

fn main() {
    let mut angle = AngleUnit::default();
    let stdin = io::stdin();

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(line) => line,
            Err(_) => break,
        };
        let expression = line.trim();
        if expression.is_empty() {
            continue;
        }

        if expression == "quit" || expression == "exit" {
            break;
        }
        if expression == "help" {
            println!("Type an expression, or 'quit' to exit.");
            continue;
        }
        if let Some(mode) = expression.strip_prefix("set angle ") {
            angle = match mode {
                "degrees" => AngleUnit::Degrees,
                "gradians" => AngleUnit::Gradians,
                _ => AngleUnit::Radians,
            };
            println!("Angle unit set to {mode}");
            continue;
        }

        match evaluate(expression, angle) {
            Ok(result) => println!("{result}"),
            Err(message) => eprintln!("Error: {message}"),
        }
        let _ = io::stdout().flush();
    }
}
