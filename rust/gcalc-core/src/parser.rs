use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::budget::EvaluationBudget;
use crate::currency::CurrencyManager;
use crate::error::CalcError;
use crate::financial;
use crate::functions;
use crate::lexer::{lex, Token, TokenKind};
use crate::number::{AngleUnit, Number, DEFAULT_PRECISION};
use crate::units::UnitManager;

#[derive(Clone, Debug)]
struct CustomFunction {
    params: Vec<String>,
    expression: String,
}

/// High-level entry point: holds variables, custom functions and settings.
///
/// Rust counterpart of `Equation` / `EquationParser`
/// (`lib/equation.vala`, `lib/equation-parser.vala`).
pub struct Calculator {
    pub angle: AngleUnit,
    pub number_base: u32,
    pub wordlen: u32,
    pub precision: u32,
    pub budget: EvaluationBudget,
    pub variables: HashMap<String, Number>,
    custom_functions: HashMap<String, CustomFunction>,
}

impl Default for Calculator {
    fn default() -> Self {
        Self::new()
    }
}

static UNIT_MANAGER: OnceLock<UnitManager> = OnceLock::new();
static CURRENCY_MANAGER: OnceLock<Mutex<CurrencyManager>> = OnceLock::new();

pub fn unit_manager() -> &'static UnitManager {
    UNIT_MANAGER.get_or_init(UnitManager::new)
}

pub fn currency_manager() -> &'static Mutex<CurrencyManager> {
    CURRENCY_MANAGER.get_or_init(|| Mutex::new(CurrencyManager::new()))
}

pub fn set_currency_rate(name: &str, rate: Number) {
    if let Ok(mut manager) = currency_manager().lock() {
        manager.set_rate(name, rate);
    }
}

impl Calculator {
    pub fn new() -> Self {
        Calculator {
            angle: AngleUnit::default(),
            number_base: 10,
            wordlen: 32,
            precision: DEFAULT_PRECISION,
            budget: EvaluationBudget::default(),
            variables: HashMap::new(),
            custom_functions: HashMap::new(),
        }
    }

    pub fn set_variable(&mut self, name: &str, value: Number) {
        self.variables.insert(name.to_string(), value);
    }

    pub fn get_variable(&self, name: &str) -> Option<&Number> {
        self.variables.get(name)
    }

    pub fn eval(&mut self, input: &str) -> Result<Number, CalcError> {
        let tokens = lex(input)?;

        if let Some(in_position) = tokens.iter().position(|token| token.kind == TokenKind::In) {
            return self.eval_conversion(&tokens, in_position);
        }

        if let Some(result) = self.try_define_function(&tokens) {
            return result;
        }

        if let TokenKind::Ident(name) = tokens[0].kind.clone() {
            if tokens.get(1).map(|token| &token.kind) == Some(&TokenKind::Equals) {
                if tokens.len() < 3 {
                    return Err(CalcError::Invalid);
                }
                if is_constant(&name)
                    || functions::is_function(&name)
                    || financial::is_financial(&name)
                {
                    return Err(CalcError::Invalid);
                }
                let value = {
                    let mut parser = Parser::new(&tokens[2..], self);
                    let value = parser.parse_expression(0)?;
                    if !parser.at_end() {
                        return Err(CalcError::Invalid);
                    }
                    value
                };
                self.variables.insert(name, value.clone());
                return Ok(value);
            }
        }

        let mut parser = Parser::new(&tokens, self);
        let value = parser.parse_expression(0)?;
        if !parser.at_end() {
            return Err(CalcError::Invalid);
        }
        Ok(value)
    }

    fn eval_conversion(
        &mut self,
        tokens: &[Token],
        in_position: usize,
    ) -> Result<Number, CalcError> {
        let left = &tokens[..in_position];
        let right = &tokens[in_position + 1..tokens.len().saturating_sub(1)];
        if right.is_empty() {
            return Err(CalcError::UnknownUnit);
        }
        let to_symbol: String = right.iter().map(|token| token.text.clone()).collect();
        let (from_symbol, expression_length) = split_trailing_unit(left);
        if from_symbol.is_empty() || expression_length == 0 {
            return Err(CalcError::UnknownUnit);
        }

        let mut expression: Vec<Token> = left[..expression_length].to_vec();
        let end = expression.last().map(|token| token.end).unwrap_or(0);
        expression.push(Token {
            kind: TokenKind::Eos,
            text: String::new(),
            start: end,
            end,
        });

        let value = {
            let mut parser = Parser::new(&expression, self);
            let value = parser.parse_expression(0)?;
            if !parser.at_end() {
                return Err(CalcError::Invalid);
            }
            value
        };

        let currencies = match currency_manager().lock() {
            Ok(guard) => guard,
            Err(_) => {
                return Err(CalcError::Arithmetic(
                    "Currency manager is unavailable".to_string(),
                ))
            }
        };
        unit_manager()
            .convert_by_symbol(&value, &from_symbol, &to_symbol, &currencies)
            .ok_or(CalcError::UnknownConversion)
    }

    fn try_define_function(&mut self, tokens: &[Token]) -> Option<Result<Number, CalcError>> {
        let name = match tokens.first().map(|token| token.kind.clone()) {
            Some(TokenKind::Ident(name)) => name,
            _ => return None,
        };
        if !matches!(
            tokens.get(1).map(|token| &token.kind),
            Some(TokenKind::LParen)
        ) {
            return None;
        }

        let mut index = 2;
        let mut params = Vec::new();
        if matches!(
            tokens.get(index).map(|token| &token.kind),
            Some(TokenKind::RParen)
        ) {
            index += 1;
        } else {
            loop {
                match tokens.get(index).map(|token| token.kind.clone()) {
                    Some(TokenKind::Ident(param)) => params.push(param),
                    _ => return None,
                }
                index += 1;
                match tokens.get(index).map(|token| &token.kind) {
                    Some(TokenKind::Semicolon) | Some(TokenKind::Comma) => index += 1,
                    Some(TokenKind::RParen) => {
                        index += 1;
                        break;
                    }
                    _ => return None,
                }
            }
        }

        if !matches!(
            tokens.get(index).map(|token| &token.kind),
            Some(TokenKind::Equals)
        ) {
            return None;
        }

        let expression_tokens = &tokens[index + 1..tokens.len().saturating_sub(1)];
        if expression_tokens.is_empty() {
            return Some(Err(CalcError::Invalid));
        }
        let expression = expression_tokens
            .iter()
            .map(|token| token.text.clone())
            .collect::<Vec<_>>()
            .join(" ");

        self.custom_functions
            .insert(name, CustomFunction { params, expression });
        Some(Ok(Number::integer(self.precision, 0)))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    ShiftLeft,
    ShiftRight,
    ShiftURight,
    And,
    Or,
    Xor,
    Nand,
    Nor,
    Xnor,
}

struct Parser<'a> {
    tokens: &'a [Token],
    position: usize,
    calc: &'a mut Calculator,
    /// True when the most recent `parse_expression` returned a bare percentage
    /// operand (`B%` with no further operators applied to it).
    bare_percent: bool,
    /// Nesting depth of `|…|`. A `|` inside an absolute value closes it instead
    /// of starting a new one, so it must not be treated as a primary.
    bar_depth: usize,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token], calc: &'a mut Calculator) -> Self {
        Parser {
            tokens,
            position: 0,
            calc,
            bare_percent: false,
            bar_depth: 0,
        }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.position]
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.position].clone();
        if self.position + 1 < self.tokens.len() {
            self.position += 1;
        }
        token
    }

    fn at_end(&self) -> bool {
        matches!(&self.peek().kind, TokenKind::Eos)
    }

    fn charge(&mut self) -> Result<(), CalcError> {
        self.calc.budget.charge(1)
    }

    fn parse_expression(&mut self, min_bp: u8) -> Result<Number, CalcError> {
        self.charge()?;
        self.bare_percent = false;
        let mut lhs = self.parse_prefix()?;

        loop {
            let kind = self.peek().kind.clone();

            let postfix_bp = match &kind {
                TokenKind::Factorial => 11,
                TokenKind::Percent => 9,
                TokenKind::Exponent(_) => 10,
                _ => 0,
            };
            if postfix_bp > 0 && postfix_bp >= min_bp {
                match kind.clone() {
                    TokenKind::Factorial => {
                        self.advance();
                        lhs = lhs.factorial(&mut self.calc.budget)?;
                    }
                    TokenKind::Percent => {
                        self.advance();
                        self.bare_percent = true;
                        lhs = lhs.divide_integer(100)?;
                    }
                    TokenKind::Exponent(exponent) => {
                        self.advance();
                        lhs = lhs.xpowy_integer(exponent, &mut self.calc.budget)?;
                    }
                    _ => {}
                }
                continue;
            }

            if kind == TokenKind::In {
                return Err(CalcError::UnknownConversion);
            }
            if kind == TokenKind::Equals {
                return Err(CalcError::Invalid);
            }

            if let Some((left_bp, right_bp, op)) = infix_binding(&kind) {
                if left_bp < min_bp {
                    break;
                }
                self.advance();
                let rhs = self.parse_expression(right_bp)?;

                // `A + B%` / `A - B%` scale A by the percentage instead of
                // adding 0.01·B, matching Vala's `do_percentage` nodes. The `%`
                // may still be pending right after the right operand, because
                // its binding power is higher than the operator's.
                // Percentage semantics apply only when the right operand is a
                // bare percentage (`A + B%`). In `A + B * C%` the `%` belongs to
                // the multiplication, so `bare_percent` is already false.
                let percentage = matches!(op, Op::Add | Op::Sub) && self.bare_percent;
                lhs = if percentage {
                    // The `%` postfix already divided the operand by 100; Vala's
                    // nodes operate on the raw percentage value.
                    let hundred = Number::integer(self.calc.precision, 100);
                    let raw = rhs.mul(&hundred);
                    // AddNode: (r + 100) / 100. SubtractNode: (r - 100) / -100.
                    let factor = if op == Op::Add {
                        raw.add(&hundred).div(&hundred)?
                    } else {
                        let minus_hundred = hundred.negate();
                        raw.sub(&hundred).div(&minus_hundred)?
                    };
                    lhs.mul(&factor)
                } else {
                    self.apply(op, lhs, rhs)?
                };
                self.bare_percent = false;
                continue;
            }

            if kind == TokenKind::Abs && self.bar_depth > 0 {
                break;
            }

            if starts_primary(&kind) {
                if 4 < min_bp {
                    break;
                }
                let rhs = self.parse_expression(5)?;
                lhs = lhs.mul(&rhs);
                continue;
            }

            break;
        }

        Ok(lhs)
    }

    fn parse_prefix(&mut self) -> Result<Number, CalcError> {
        self.charge()?;
        let kind = self.peek().kind.clone();

        match kind {
            TokenKind::Number(text) => {
                self.advance();
                Number::from_str_radix(&text, self.calc.number_base, self.calc.precision)
            }
            TokenKind::Ident(name) => {
                self.advance();
                self.parse_identifier(name)
            }
            TokenKind::LParen => {
                self.advance();
                let value = self.parse_expression(0)?;
                self.expect(TokenKind::RParen)?;
                Ok(value)
            }
            TokenKind::Plus => {
                self.advance();
                self.parse_expression(10)
            }
            TokenKind::Minus => {
                self.advance();
                let value = self.parse_expression(10)?;
                Ok(value.negate())
            }
            TokenKind::Not => {
                self.advance();
                let value = self.parse_expression(6)?;
                let wordlen = self.calc.wordlen;
                value.not_op(wordlen, &mut self.calc.budget)
            }
            TokenKind::Mod => {
                self.advance();
                let args = self.parse_call_arguments("mod")?;
                let angle = self.calc.angle;
                let precision = self.calc.precision;
                let wordlen = self.calc.wordlen;
                functions::call(
                    "mod",
                    &args,
                    angle,
                    &mut self.calc.budget,
                    precision,
                    wordlen,
                )
            }
            TokenKind::Root => {
                self.advance();
                let value = self.parse_expression(10)?;
                value.sqrt()
            }
            TokenKind::Root3 => {
                self.advance();
                let value = self.parse_expression(10)?;
                Ok(value.cbrt())
            }
            TokenKind::Root4 => {
                self.advance();
                let value = self.parse_expression(10)?;
                value.root(4, &mut self.calc.budget)
            }
            TokenKind::Abs => {
                if self.bar_depth > 0 {
                    // This `|` closes the enclosing absolute value.
                    return Err(CalcError::Invalid);
                }
                self.advance();
                self.bar_depth += 1;
                let value = self.parse_expression(0);
                self.bar_depth -= 1;
                let value = value?;
                self.expect(TokenKind::Abs)?;
                Ok(value.abs())
            }
            TokenKind::FloorL => {
                self.advance();
                let value = self.parse_expression(0)?;
                self.expect(TokenKind::FloorR)?;
                Ok(value.floor())
            }
            TokenKind::RoundL => {
                self.advance();
                let value = self.parse_expression(0)?;
                self.expect(TokenKind::RoundR)?;
                Ok(value.round())
            }
            TokenKind::CeilL => {
                self.advance();
                let value = self.parse_expression(0)?;
                self.expect(TokenKind::CeilR)?;
                Ok(value.ceil())
            }
            TokenKind::FracL => {
                self.advance();
                let value = self.parse_expression(0)?;
                self.expect(TokenKind::FracR)?;
                // Vala's `FractionalComponentNode` is x - floor(x), so negative
                // inputs yield a positive fraction.
                Ok(value.sub(&value.floor()))
            }
            _ => Err(CalcError::Invalid),
        }
    }

    fn expect(&mut self, expected: TokenKind) -> Result<(), CalcError> {
        if self.peek().kind == expected {
            self.advance();
            Ok(())
        } else {
            Err(CalcError::Invalid)
        }
    }

    fn parse_identifier(&mut self, name: String) -> Result<Number, CalcError> {
        if functions::is_function(&name) {
            let args = self.parse_call_arguments(&name)?;
            let angle = self.calc.angle;
            let precision = self.calc.precision;
            let wordlen = self.calc.wordlen;
            return functions::call(
                &name,
                &args,
                angle,
                &mut self.calc.budget,
                precision,
                wordlen,
            );
        }

        if financial::is_financial(&name) {
            let args = self.parse_call_arguments(&name)?;
            return financial::call(&name, &args, &mut self.calc.budget);
        }

        if let Some(function) = self.calc.custom_functions.get(&name).cloned() {
            let args = self.parse_call_arguments(&name)?;
            if args.len() != function.params.len() {
                return Err(CalcError::UnknownFunction(format!(
                    "Function “{name}” expects {} arguments",
                    function.params.len()
                )));
            }
            let mut child = Calculator::new();
            child.angle = self.calc.angle;
            child.wordlen = self.calc.wordlen;
            child.precision = self.calc.precision;
            child.variables = self.calc.variables.clone();
            child.custom_functions = self.calc.custom_functions.clone();
            for (param, value) in function.params.iter().zip(args.iter()) {
                child.set_variable(param, value.clone());
            }
            return child.eval(&function.expression);
        }

        if let Some(value) = constant_value(&name, self.calc.precision) {
            return Ok(value);
        }

        if let Some(value) = self.calc.variables.get(&name) {
            return Ok(value.clone());
        }

        Err(CalcError::UnknownVariable(name))
    }

    fn parse_call_arguments(&mut self, _name: &str) -> Result<Vec<Number>, CalcError> {
        let mut args = Vec::new();

        if matches!(&self.peek().kind, TokenKind::LParen) {
            self.advance();
            if matches!(&self.peek().kind, TokenKind::RParen) {
                self.advance();
                return Ok(args);
            }
            loop {
                args.push(self.parse_expression(0)?);
                match self.peek().kind.clone() {
                    TokenKind::Semicolon | TokenKind::Comma => {
                        self.advance();
                    }
                    TokenKind::RParen => {
                        self.advance();
                        break;
                    }
                    _ => return Err(CalcError::Invalid),
                }
            }
        } else {
            args.push(self.parse_expression(7)?);
        }

        Ok(args)
    }

    fn apply(&mut self, op: Op, left: Number, right: Number) -> Result<Number, CalcError> {
        let wordlen = self.calc.wordlen;
        match op {
            Op::Add => Ok(left.add(&right)),
            Op::Sub => Ok(left.sub(&right)),
            Op::Mul => Ok(left.mul(&right)),
            Op::Div => left.div(&right),
            Op::Mod => left.modulus_divide(&right),
            Op::Pow => left.pow(&right, &mut self.calc.budget),
            Op::ShiftLeft => left.left_shift(&right, wordlen, &mut self.calc.budget),
            Op::ShiftRight => left.right_shift(&right, wordlen, &mut self.calc.budget),
            Op::ShiftURight => left.unsigned_right_shift(&right, wordlen, &mut self.calc.budget),
            Op::And => left.and_op(&right, wordlen, &mut self.calc.budget),
            Op::Or => left.or_op(&right, wordlen, &mut self.calc.budget),
            Op::Xor => left.xor_op(&right, wordlen, &mut self.calc.budget),
            Op::Nand => left.nand_op(&right, wordlen, &mut self.calc.budget),
            Op::Nor => left.nor_op(&right, wordlen, &mut self.calc.budget),
            Op::Xnor => left.xnor_op(&right, wordlen, &mut self.calc.budget),
        }
    }
}

fn split_trailing_unit(tokens: &[Token]) -> (String, usize) {
    let mut index = tokens.len();
    while index > 0 && matches!(tokens[index - 1].kind, TokenKind::Exponent(_)) {
        index -= 1;
    }
    if index > 0 && matches!(tokens[index - 1].kind, TokenKind::Ident(_)) {
        let start = index - 1;
        let symbol: String = tokens[start..]
            .iter()
            .map(|token| token.text.clone())
            .collect();
        return (symbol, start);
    }
    (String::new(), tokens.len())
}

fn infix_binding(kind: &TokenKind) -> Option<(u8, u8, Op)> {
    use TokenKind::*;
    let binding = match kind {
        Plus => (3, 4, Op::Add),
        Minus => (3, 4, Op::Sub),
        Star => (4, 5, Op::Mul),
        Slash => (5, 6, Op::Div),
        Mod => (5, 6, Op::Mod),
        Power => (10, 10, Op::Pow),
        ShiftLeft => (8, 9, Op::ShiftLeft),
        ShiftRight => (8, 9, Op::ShiftRight),
        ShiftURight => (8, 9, Op::ShiftURight),
        And => (8, 9, Op::And),
        Or => (8, 9, Op::Or),
        Xor => (8, 9, Op::Xor),
        Nand => (8, 9, Op::Nand),
        Nor => (8, 9, Op::Nor),
        Xnor => (8, 9, Op::Xnor),
        _ => return None,
    };
    Some(binding)
}

fn starts_primary(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Number(_)
            | TokenKind::Ident(_)
            | TokenKind::LParen
            | TokenKind::Abs
            | TokenKind::Root
            | TokenKind::Root3
            | TokenKind::Root4
            | TokenKind::FloorL
            | TokenKind::CeilL
            | TokenKind::FracL
            | TokenKind::RoundL
    )
}

fn is_constant(name: &str) -> bool {
    constant_value(name, DEFAULT_PRECISION).is_some()
}

fn constant_value(name: &str, precision: u32) -> Option<Number> {
    let value = match name {
        "pi" | "π" => Number::pi(precision),
        "e" => Number::e(precision),
        "tau" | "τ" => Number::tau(precision),
        "phi" | "φ" => Number::phi(precision),
        "i" => Number::i(precision),
        "c₀" => Number::from_str("299792458", precision).ok()?,
        "е" => Number::from_str("0.0000000000000000001602176634", precision).ok()?,
        "Z₀" => Number::from_str("376.730313412", precision).ok()?,
        "μ₀" => Number::from_str("0.00000125663706127", precision).ok()?,
        "ε₀" => Number::from_str("0.0000000000088541878188", precision).ok()?,
        "h" => Number::from_str("0.000000000000000000000000000000000662607015", precision).ok()?,
        "α" => Number::from_str("0.0072973525643", precision).ok()?,
        "mₑ" => {
            Number::from_str("0.00000000000000000000000000000091093837139", precision).ok()?
        }
        "mₚ" => Number::from_str("0.00000000000000000000000000167262192595", precision).ok()?,
        "k" => Number::from_str("0.00000000000000000000001380649", precision).ok()?,
        "mᵤ" => Number::from_str("0.00000000000000000000000000166053906892", precision).ok()?,
        "R" => Number::from_str("8.31446261815324", precision).ok()?,
        "σ" => Number::from_str("0.00000005670374419", precision).ok()?,
        "Nᴀ" => Number::from_str("602214076000000000000000", precision).ok()?,
        "G" => Number::from_str("0.000000000066743", precision).ok()?,
        "g" => Number::from_str("9.80665", precision).ok()?,
        _ => return None,
    };
    Some(value)
}
