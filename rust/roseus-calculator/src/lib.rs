//! Roseus Calculator.
//!
//! The library half holds the editable equation model, so it can be tested
//! without a display server. The binary wires it to GTK.

pub mod equation;
pub mod i18n;

// The widgets need an initialised GTK, so they stay in the binary.
