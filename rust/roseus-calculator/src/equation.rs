//! Math equation model: the editing buffer plus solve pipeline.
//!
//! Rust counterpart of `lib/math-equation.vala`. The Vala class subclasses
//! `GtkSource.Buffer`; here the buffer is owned and driven explicitly, which
//! keeps the editing semantics testable without a display server.

use gcalc_core::{AngleUnit, CalcError, Number, Serializer};

pub const ANS_STRING: &str = "_ ";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NumberMode {
    #[default]
    Normal,
    Superscript,
    Subscript,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CursorGravity {
    #[default]
    Neutral,
    Right,
}

/// Result of a solve attempt, shaped for the UI.
#[derive(Clone, Debug, Default)]
pub struct SolveResult {
    pub number: Option<Number>,
    pub text: String,
    pub status: String,
    pub error: Option<String>,
    pub error_start: usize,
    pub error_end: usize,
    pub representation_base: u32,
}

/// Editing state of the current expression.
#[derive(Debug)]
pub struct MathEquation {
    pub text: String,
    pub cursor: usize,
    pub selection: Option<(usize, usize)>,

    pub ans: Number,
    pub is_real_ans: bool,

    pub number_mode: NumberMode,
    pub number_base: u32,
    pub word_size: u32,
    pub accuracy: i32,
    pub angle_units: AngleUnit,
    pub show_thousands_separators: bool,
    pub show_trailing_zeroes: bool,
    pub serializer: Serializer,

    pub status: String,
    pub error_token_start: usize,
    pub error_token_end: usize,
    pub base_label: String,

    pub in_solve: bool,
    pub variables: std::collections::BTreeMap<String, Number>,

    undo_stack: Vec<(String, usize)>,
    redo_stack: Vec<(String, usize)>,
}

impl Default for MathEquation {
    fn default() -> Self {
        Self::new()
    }
}

impl MathEquation {
    pub fn new() -> Self {
        MathEquation {
            text: String::new(),
            cursor: 0,
            selection: None,
            ans: Number::from_i64(0),
            is_real_ans: false,
            number_mode: NumberMode::Normal,
            number_base: 10,
            word_size: 32,
            accuracy: 9,
            angle_units: AngleUnit::default(),
            show_thousands_separators: false,
            show_trailing_zeroes: false,
            serializer: Serializer::default(),
            status: String::new(),
            error_token_start: 0,
            error_token_end: 0,
            base_label: String::new(),
            in_solve: false,
            variables: std::collections::BTreeMap::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    // ----- editing -------------------------------------------------------

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn has_selection(&self) -> bool {
        self.selection
            .map(|(start, end)| start != end)
            .unwrap_or(false)
    }

    pub fn has_undo_action(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn has_redo_action(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    fn snapshot(&mut self) {
        self.undo_stack.push((self.text.clone(), self.cursor));
        self.redo_stack.clear();
        if self.undo_stack.len() > 200 {
            self.undo_stack.remove(0);
        }
    }

    pub fn undo(&mut self) -> bool {
        match self.undo_stack.pop() {
            Some((text, cursor)) => {
                self.redo_stack.push((self.text.clone(), self.cursor));
                self.text = text;
                self.cursor = cursor.min(self.text.len());
                self.selection = None;
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self) -> bool {
        match self.redo_stack.pop() {
            Some((text, cursor)) => {
                self.undo_stack.push((self.text.clone(), self.cursor));
                self.text = text;
                self.cursor = cursor.min(self.text.len());
                self.selection = None;
                true
            }
            None => false,
        }
    }

    pub fn clear(&mut self) {
        self.snapshot();
        self.text.clear();
        self.cursor = 0;
        self.selection = None;
        self.status.clear();
        self.error_token_start = 0;
        self.error_token_end = 0;
    }

    pub fn set_text(&mut self, text: &str) {
        self.snapshot();
        self.text = text.to_string();
        self.cursor = self.text.len();
        self.selection = None;
    }

    /// Insert `value` at the cursor, replacing the current selection.
    pub fn insert(&mut self, value: &str) {
        self.snapshot();
        let (start, end) = self.selection_range();
        self.text.replace_range(start..end, value);
        self.cursor = start + value.len();
        self.selection = None;
    }

    fn selection_range(&self) -> (usize, usize) {
        match self.selection {
            Some((start, end)) => (start.min(self.text.len()), end.min(self.text.len())),
            None => (
                self.cursor.min(self.text.len()),
                self.cursor.min(self.text.len()),
            ),
        }
    }

    pub fn insert_digit(&mut self, digit: u32) {
        let text = if self.number_base <= 10 {
            char::from_digit(digit, 10).map(|c| c.to_string())
        } else {
            char::from_digit(digit, 16).map(|c| c.to_uppercase().to_string())
        };
        if let Some(text) = text {
            self.insert(&text);
        }
    }

    pub fn insert_alpha(&mut self, text: &str) {
        self.insert(text);
    }

    pub fn insert_numeric_point(&mut self) {
        self.insert(&self.serializer.radix.to_string());
    }

    /// Insert a minus sign, upgrading to a superscript when appropriate.
    pub fn insert_subtract(&mut self) {
        if self.number_mode == NumberMode::Superscript && !self.has_selection() {
            self.insert("⁻");
        } else {
            self.insert("−");
        }
    }

    pub fn insert_brackets(&mut self, opening: char, closing: char) {
        if let Some((start, end)) = self.selection {
            let (start, end) = (start.min(self.text.len()), end.min(self.text.len()));
            let selected = self.text[start..end].to_string();
            self.snapshot();
            let replacement = format!("{opening}{selected}{closing}");
            self.text.replace_range(start..end, &replacement);
            self.cursor = start + replacement.len();
            self.selection = None;
        } else {
            self.insert(&format!("{opening}{closing}"));
            self.cursor -= closing.len_utf8();
        }
    }

    pub fn insert_symbol(&mut self, symbol: &str, after: bool) {
        if after {
            self.insert(symbol);
        } else {
            self.insert(symbol);
            self.cursor -= symbol.len();
        }
    }

    pub fn insert_exponent(&mut self, prefix: &str) {
        if !self.text.ends_with(prefix) {
            self.insert(prefix);
            self.insert("⁰");
            self.cursor -= "⁰".len();
        }
    }

    pub fn insert_square(&mut self) {
        self.insert("²");
    }

    pub fn insert_nth_root(&mut self) {
        if self.has_selection() {
            // Wrap the selection in a root with an editable degree.
            if let Some((start, end)) = self.selection {
                let (start, end) = (start.min(self.text.len()), end.min(self.text.len()));
                let selected = self.text[start..end].to_string();
                self.snapshot();
                let replacement = format!("₀√({selected})");
                self.text.replace_range(start..end, &replacement);
                self.cursor = start + "₀".len();
                self.selection = None;
            }
        } else {
            self.insert("₀√");
            self.cursor -= "√".len();
        }
    }

    pub fn insert_logarithm(&mut self) {
        if !self.has_selection() {
            self.insert("log₁₀");
            self.cursor -= "₁₀".len();
        } else {
            self.insert("log");
        }
    }

    pub fn insert_function(&mut self, name: &str) {
        self.insert(&format!("{name}()"));
        self.cursor -= 1;
    }

    pub fn backspace(&mut self) {
        if self.has_selection() {
            self.insert("");
            return;
        }
        if self.cursor == 0 {
            return;
        }
        let mut chars: Vec<char> = self.text.chars().collect();
        let index = self.text[..self.cursor.min(self.text.len())]
            .chars()
            .count();
        if index == 0 {
            return;
        }
        chars.remove(index - 1);
        self.snapshot();
        self.text = chars.into_iter().collect();
        self.cursor = self
            .text
            .char_indices()
            .nth(index - 1)
            .map(|(offset, _)| offset)
            .unwrap_or(self.text.len());
        self.selection = None;
    }

    pub fn remove_trailing_spaces(&mut self) {
        while self.text.ends_with(' ') {
            self.text.pop();
            self.cursor = self.cursor.min(self.text.len());
        }
    }

    /// Number of digits the current base accepts.
    pub fn get_digit_text(&self, digit: u32) -> Option<char> {
        char::from_digit(digit, self.number_base.max(2)).map(|c| {
            if self.number_base > 10 {
                c.to_ascii_uppercase()
            } else {
                c
            }
        })
    }

    // ----- solving -------------------------------------------------------

    /// Evaluate without consuming `ans` or mutating state, for the live preview
    /// shown under the expression. Returns `None` when the input is empty.
    pub fn evaluate_preview(&mut self) -> Option<String> {
        let expression = self.solve_expression();
        if expression.trim().is_empty() {
            return None;
        }

        let mut calculator = gcalc_core::Calculator::new();
        calculator.angle = self.angle_units;
        calculator.wordlen = self.word_size;
        calculator.number_base = self.number_base;
        for (name, value) in &self.variables {
            calculator.set_variable(name, value.clone());
        }
        calculator.set_variable("ans", self.ans.clone());
        let value = calculator.eval(&expression).ok()?;
        let serializer = self.serializer_for_answer();
        Some(serializer.to_string(&value))
    }

    /// Evaluate the buffer, updating ans/status/serializer state.
    pub fn solve(&mut self) -> SolveResult {
        let expression = self.solve_expression();
        if expression.trim().is_empty() {
            self.status.clear();
            self.error_token_start = 0;
            self.error_token_end = 0;
            return SolveResult::default();
        }

        self.in_solve = true;
        let mut calculator = gcalc_core::Calculator::new();
        calculator.angle = self.angle_units;
        calculator.wordlen = self.word_size;
        calculator.number_base = self.number_base;
        for (name, value) in &self.variables {
            calculator.set_variable(name, value.clone());
        }
        calculator.set_variable("ans", self.ans.clone());

        let result = calculator.eval(&expression);
        self.in_solve = false;

        match result {
            Ok(value) => {
                self.ans = value.clone();
                self.is_real_ans = true;
                self.status.clear();
                self.error_token_start = 0;
                self.error_token_end = 0;
                // Persist variables the expression may have assigned.
                self.variables = calculator
                    .variables
                    .iter()
                    .filter(|(name, _)| name.as_str() != "ans")
                    .map(|(name, value)| (name.clone(), value.clone()))
                    .collect();
                self.base_label = self.make_base_label(self.number_base);
                let serializer = self.serializer_for_answer();
                SolveResult {
                    number: Some(value.clone()),
                    text: serializer.to_string(&value),
                    status: String::new(),
                    error: None,
                    error_start: 0,
                    error_end: 0,
                    representation_base: serializer.representation_base,
                }
            }
            Err(error) => {
                let message = describe_error(&error);
                self.status = message.clone();
                let (start, end) = error_span(&error, expression.chars().count());
                self.error_token_start = start;
                self.error_token_end = end;
                self.base_label = self.make_base_label(self.number_base);
                SolveResult {
                    number: None,
                    text: String::new(),
                    status: message.clone(),
                    error: Some(message),
                    error_start: start,
                    error_end: end,
                    representation_base: self.number_base,
                }
            }
        }
    }

    fn solve_expression(&self) -> String {
        self.text.clone()
    }

    fn serializer_for_answer(&self) -> Serializer {
        let mut serializer = self.serializer.clone();
        serializer.number_base = self.number_base;
        serializer.representation_base = self.number_base;
        serializer.trailing_digits = self.accuracy;
        serializer.show_thousands_separators = self.show_thousands_separators;
        serializer.show_trailing_zeroes = self.show_trailing_zeroes;
        serializer
    }

    pub fn make_base_label(&self, base: u32) -> String {
        use crate::i18n::translate;
        match base {
            2 => translate("Bin"),
            8 => translate("Oct"),
            16 => translate("Hex"),
            _ => translate("Dec"),
        }
    }

    /// Insert the previous answer, replacing `ANS_STRING` when present.
    pub fn insert_selected(&mut self, answer: &str) {
        self.insert(answer);
    }

    pub fn display_selected(&mut self, text: &str) {
        self.set_text(text);
    }

    pub fn copy_text(&self) -> String {
        match self.selection {
            Some((start, end)) if start != end => {
                let (start, end) = (start.min(self.text.len()), end.min(self.text.len()));
                self.text[start..end].to_string()
            }
            _ => self.text.clone(),
        }
    }

    /// Replace newlines with spaces so pasted content stays a single line.
    pub fn sanitize_paste(text: &str) -> String {
        text.replace(['\n', '\r'], " ")
    }
}

fn describe_error(error: &CalcError) -> String {
    use crate::i18n::translate;
    match error {
        CalcError::UnknownVariable(name) => format!("{} “{name}”", translate("Unknown variable")),
        CalcError::UnknownFunction(name) => format!("{} “{name}”", translate("Unknown function")),
        CalcError::UnknownConversion => translate("Unknown conversion"),
        CalcError::UnknownUnit => translate("Unknown unit"),
        CalcError::UnknownRate => translate("Unknown exchange rate"),
        CalcError::Invalid => translate("Malformed expression"),
        other => other.to_string(),
    }
}

fn error_span(_error: &CalcError, expression_length: usize) -> (usize, usize) {
    (expression_length, expression_length)
}
