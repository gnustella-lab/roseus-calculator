use std::fmt;

/// Errors produced while lexing or evaluating an expression.
///
/// The variants mirror the `ErrorCode` enum from the Vala engine
/// (`lib/equation.vala`) so callers can map them back one-to-one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcError {
    Invalid,
    UnknownVariable(String),
    UnknownFunction(String),
    UnknownConversion,
    UnknownUnit,
    UnknownRate,
    Arithmetic(String),
    TimedOut,
    ResourceLimit(String),
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::Invalid => write!(f, "Invalid expression"),
            CalcError::UnknownVariable(name) => write!(f, "Unknown variable “{name}”"),
            CalcError::UnknownFunction(name) => write!(f, "Unknown function “{name}”"),
            CalcError::UnknownConversion => write!(f, "Unknown conversion"),
            CalcError::UnknownUnit => write!(f, "Unknown unit"),
            CalcError::UnknownRate => write!(f, "Unknown exchange rate"),
            CalcError::Arithmetic(message) => write!(f, "{message}"),
            CalcError::TimedOut => write!(f, "Evaluation timed out"),
            CalcError::ResourceLimit(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for CalcError {}
