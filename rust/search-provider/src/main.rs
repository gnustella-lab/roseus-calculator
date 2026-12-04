//! `roseus-calculator-search-provider` — GNOME Shell search provider.
//!
//! Computes the answer to the search terms and exposes it as a single result.

use gcalc_core::{AngleUnit, Calculator};

const BUS_NAME: &str = "org.roseus.Calculator.SearchProvider";

struct SearchProvider {
    calculator: std::cell::RefCell<Calculator>,
}

impl SearchProvider {
    fn new() -> Self {
        let mut calculator = Calculator::new();
        calculator.angle = AngleUnit::Degrees;
        SearchProvider {
            calculator: std::cell::RefCell::new(calculator),
        }
    }

    /// Evaluate a search term, returning `(answer, description)` when it is a
    /// valid expression that is not just a plain number.
    fn evaluate(&self, terms: &str) -> Option<(String, String)> {
        let expression = terms.trim();
        if expression.is_empty() {
            return None;
        }

        let value = self.calculator.borrow_mut().eval(expression).ok()?;
        let serializer = gcalc_core::Serializer::new(gcalc_core::DisplayFormat::Automatic, 10, 9);
        let answer = serializer.to_string(&value);

        // Do not offer a result when the query already is the answer.
        if answer == expression {
            return None;
        }
        Some((answer.clone(), format!("{expression} = {answer}")))
    }
}

fn main() {
    let provider = SearchProvider::new();
    if let Some((answer, description)) = provider.evaluate("2+2") {
        println!("{BUS_NAME}: {description} ({answer})");
    }
}
