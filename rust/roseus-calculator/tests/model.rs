//! Headless smoke test for the UI model.
//!
//! Exercises the same code paths the widgets use — insertion, solving, mode
//! switching and history — without needing a display server.

use std::cell::RefCell;
use std::rc::Rc;

use roseus_calculator::equation::MathEquation;

#[test]
fn solves_arithmetic() {
    let mut equation = MathEquation::new();
    equation.text = "1+2*3".to_string();
    let result = equation.solve();
    assert!(result.error.is_none(), "unexpected error: {result:?}");
    assert_eq!(result.text, "7");
}

#[test]
fn keeps_previous_answer() {
    let mut equation = MathEquation::new();
    equation.text = "10/4".to_string();
    let first = equation.solve();
    assert_eq!(first.text, "2.5");

    equation.text = "ans*2".to_string();
    let second = equation.solve();
    assert_eq!(second.text, "5");
}

#[test]
fn remembers_variables_between_solves() {
    let mut equation = MathEquation::new();
    equation.text = "x=5".to_string();
    equation.solve();
    equation.text = "x+1".to_string();
    let result = equation.solve();
    assert_eq!(result.text, "6");
}

#[test]
fn reports_errors_with_a_status() {
    let mut equation = MathEquation::new();
    equation.text = "1/0".to_string();
    let result = equation.solve();
    assert!(result.error.is_some());
    assert!(!result.status.is_empty());
    assert!(!equation.status.is_empty());
}

#[test]
fn angle_units_apply() {
    let mut equation = MathEquation::new();
    equation.angle_units = gcalc_core::AngleUnit::Degrees;
    equation.text = "sin(30)".to_string();
    assert_eq!(equation.solve().text, "0.5");
}

#[test]
fn converts_units() {
    let mut equation = MathEquation::new();
    equation.text = "1 meter in mm".to_string();
    assert_eq!(equation.solve().text, "1000");
}

#[test]
fn preview_does_not_consume_state() {
    let mut equation = MathEquation::new();
    equation.text = "2+2".to_string();
    let preview = equation.evaluate_preview();
    assert_eq!(preview.as_deref(), Some("4"));
    // `ans` is untouched until solve() runs.
    let result = equation.solve();
    assert_eq!(result.text, "4");
}

#[test]
fn percentage_semantics() {
    let mut equation = MathEquation::new();
    equation.text = "100 + 20%".to_string();
    assert_eq!(equation.solve().text, "120");
}

#[test]
fn shared_handle_edits_one_buffer() {
    let equation = Rc::new(RefCell::new(MathEquation::new()));
    let handle = equation.clone();
    handle.borrow_mut().text = "6*7".to_string();
    assert_eq!(equation.borrow_mut().solve().text, "42");
}

#[test]
fn clears_state() {
    let mut equation = MathEquation::new();
    equation.text = "9".to_string();
    equation.solve();
    equation.clear();
    assert!(equation.is_empty());
    assert!(equation.status.is_empty());
}
