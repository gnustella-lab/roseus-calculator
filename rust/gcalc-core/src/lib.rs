//! `gcalc-core` — a Rust port of the Roseus Calculator math engine.
//!
//! This crate ports the numerical core found under `lib/` in the Vala
//! implementation: the arbitrary-precision complex `Number`, the lexer, the
//! expression parser/evaluator, the built-in and financial function libraries,
//! unit/currency conversion, the serializer and the evaluation budget.
//!
//! The GTK4 user interface remains in Vala. `ffi` exposes a small C ABI so the
//! Vala code can call into the Rust engine (see `include/gcalc_core.h`).

pub mod budget;
pub mod currency;
pub mod error;
pub mod ffi;
pub mod financial;
pub mod format;
pub mod functions;
pub mod lexer;
pub mod number;
pub mod parser;
pub mod units;

pub use budget::EvaluationBudget;
pub use currency::{Currency, CurrencyManager};
pub use error::CalcError;
pub use format::{DisplayFormat, Serializer};
pub use number::{AngleUnit, Number, DEFAULT_PRECISION};
pub use parser::{currency_manager, set_currency_rate, unit_manager, Calculator};
pub use units::{Unit, UnitCategory, UnitManager};

/// Evaluate a single expression with default settings.
pub fn evaluate(expression: &str) -> Result<Number, CalcError> {
    let mut calculator = Calculator::new();
    calculator.eval(expression)
}
