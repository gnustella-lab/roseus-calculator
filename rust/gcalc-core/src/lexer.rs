use crate::error::CalcError;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Number(String),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Mod,
    Power,
    Factorial,
    Percent,
    LParen,
    RParen,
    Abs,
    FloorL,
    FloorR,
    CeilL,
    CeilR,
    FracL,
    FracR,
    RoundL,
    RoundR,
    Root,
    Root3,
    Root4,
    Semicolon,
    Comma,
    Equals,
    ShiftLeft,
    ShiftRight,
    ShiftURight,
    And,
    Or,
    Xor,
    Nand,
    Nor,
    Xnor,
    Not,
    In,
    Exponent(i64),
    Eos,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub text: String,
    pub start: usize,
    pub end: usize,
}

pub fn lex(input: &str) -> Result<Vec<Token>, CalcError> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0usize;

    while index < chars.len() {
        let c = chars[index];
        if c.is_whitespace() {
            index += 1;
            continue;
        }

        let start = index;

        if c == '⁻' || is_super_digit(c) {
            let (kind, next) = lex_superscript(&chars, index)?;
            tokens.push(Token {
                kind,
                text: chars[start..next].iter().collect(),
                start,
                end: next,
            });
            index = next;
            continue;
        }

        if c.is_ascii_digit() {
            let (kind, next) = lex_number(&chars, index)?;
            tokens.push(Token {
                kind,
                text: chars[start..next].iter().collect(),
                start,
                end: next,
            });
            index = next;
            continue;
        }

        if is_ident_start(c) {
            let mut next = index + 1;
            while next < chars.len() && is_ident_continue(chars[next]) {
                next += 1;
            }
            let text: String = chars[index..next].iter().collect();
            let kind = keyword_kind(&text);
            tokens.push(Token {
                kind,
                text,
                start,
                end: next,
            });
            index = next;
            continue;
        }

        let kind = operator_kind(c).ok_or(CalcError::Invalid)?;
        tokens.push(Token {
            kind,
            text: c.to_string(),
            start,
            end: index + 1,
        });
        index += 1;
    }

    let end = chars.len();
    tokens.push(Token {
        kind: TokenKind::Eos,
        text: String::new(),
        start: end,
        end,
    });
    Ok(tokens)
}

fn lex_superscript(chars: &[char], start: usize) -> Result<(TokenKind, usize), CalcError> {
    let mut index = start;
    let mut sign = 1i64;
    if chars[index] == '⁻' {
        sign = -1;
        index += 1;
    }
    let mut value = 0i64;
    let mut found = false;
    while index < chars.len() {
        if let Some(digit) = super_digit_value(chars[index]) {
            value = value * 10 + digit as i64;
            index += 1;
            found = true;
        } else {
            break;
        }
    }
    if !found {
        return Err(CalcError::Invalid);
    }
    Ok((TokenKind::Exponent(sign * value), index))
}

fn lex_number(chars: &[char], start: usize) -> Result<(TokenKind, usize), CalcError> {
    let mut index = start;

    if chars[index] == '0' && index + 1 < chars.len() {
        let marker = chars[index + 1].to_ascii_lowercase();
        let radix = match marker {
            'x' => Some(16),
            'b' => Some(2),
            'o' => Some(8),
            _ => None,
        };
        if let Some(radix) = radix {
            index += 2;
            let digits_start = index;
            while index < chars.len() && is_radix_digit(chars[index], radix) {
                index += 1;
            }
            if index == digits_start {
                return Err(CalcError::Invalid);
            }
            let text: String = chars[start..index].iter().collect();
            return Ok((TokenKind::Number(text), index));
        }
    }

    while index < chars.len() && chars[index].is_ascii_digit() {
        index += 1;
    }
    if index < chars.len() && (chars[index] == '.' || chars[index] == ',') {
        index += 1;
        while index < chars.len() && chars[index].is_ascii_digit() {
            index += 1;
        }
    }

    let text: String = chars[start..index]
        .iter()
        .map(|c| if *c == ',' { '.' } else { *c })
        .collect();
    Ok((TokenKind::Number(text), index))
}

fn keyword_kind(text: &str) -> TokenKind {
    match text.to_ascii_lowercase().as_str() {
        "mod" => TokenKind::Mod,
        "and" => TokenKind::And,
        "or" => TokenKind::Or,
        "xor" => TokenKind::Xor,
        "nand" => TokenKind::Nand,
        "nor" => TokenKind::Nor,
        "xnor" | "nxor" => TokenKind::Xnor,
        "not" => TokenKind::Not,
        "in" | "to" => TokenKind::In,
        _ => TokenKind::Ident(text.to_string()),
    }
}

fn operator_kind(c: char) -> Option<TokenKind> {
    let kind = match c {
        '+' => TokenKind::Plus,
        '-' | '−' | '–' => TokenKind::Minus,
        '*' | '×' | '·' => TokenKind::Star,
        '/' | '÷' | '∕' => TokenKind::Slash,
        '^' => TokenKind::Power,
        '!' => TokenKind::Factorial,
        '%' => TokenKind::Percent,
        '(' => TokenKind::LParen,
        ')' => TokenKind::RParen,
        '|' => TokenKind::Abs,
        '{' => TokenKind::FracL,
        '}' => TokenKind::FracR,
        '⌊' => TokenKind::FloorL,
        '⌋' => TokenKind::FloorR,
        // `[x]` is the round bracket in Vala's grammar, distinct from `⌊x⌋`.
        '[' => TokenKind::RoundL,
        ']' => TokenKind::RoundR,
        '⌈' => TokenKind::CeilL,
        '⌉' => TokenKind::CeilR,
        '√' => TokenKind::Root,
        '∛' => TokenKind::Root3,
        '∜' => TokenKind::Root4,
        ';' => TokenKind::Semicolon,
        ',' => TokenKind::Comma,
        '=' => TokenKind::Equals,
        '«' | '≪' => TokenKind::ShiftLeft,
        '»' | '≫' => TokenKind::ShiftRight,
        '⋙' => TokenKind::ShiftURight,
        '¬' | '~' => TokenKind::Not,
        '∧' => TokenKind::And,
        '∨' => TokenKind::Or,
        '⊻' | '⊕' => TokenKind::Xor,
        '⊼' => TokenKind::Nand,
        '⊽' => TokenKind::Nor,
        '⊙' => TokenKind::Xnor,
        _ => return None,
    };
    Some(kind)
}

fn is_radix_digit(c: char, radix: u32) -> bool {
    c.is_digit(radix)
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == '\\' || c == '°' || c == '˚'
}

fn is_ident_continue(c: char) -> bool {
    if is_super_digit(c) || c == '⁻' {
        return false;
    }
    c.is_alphabetic() || c.is_ascii_digit() || is_sub_digit(c) || c == '_' || c == '\\'
}

fn is_super_digit(c: char) -> bool {
    super_digit_value(c).is_some()
}

fn super_digit_value(c: char) -> Option<u32> {
    match c {
        '⁰' => Some(0),
        '¹' => Some(1),
        '²' => Some(2),
        '³' => Some(3),
        '⁴' => Some(4),
        '⁵' => Some(5),
        '⁶' => Some(6),
        '⁷' => Some(7),
        '⁸' => Some(8),
        '⁹' => Some(9),
        _ => None,
    }
}

fn is_sub_digit(c: char) -> bool {
    matches!(c, '₀' | '₁' | '₂' | '₃' | '₄' | '₅' | '₆' | '₇' | '₈' | '₉')
}
