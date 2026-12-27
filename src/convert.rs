//! Pure conversion and calculator math shared by every screen.
//! No UI or platform dependencies live here so everything is unit-testable on the host.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// Number formatting
// ---------------------------------------------------------------------------

pub fn group_digits(int: &str, lakh: bool) -> String {
    let len = int.len();
    if !lakh || len <= 3 {
        if len <= 3 {
            return int.to_string();
        }
        let mut out = String::new();
        let first = len % 3;
        if first > 0 {
            out.push_str(&int[..first]);
        }
        let mut i = first;
        while i < len {
            if !out.is_empty() {
                out.push(',');
            }
            out.push_str(&int[i..i + 3]);
            i += 3;
        }
        return out;
    }
    let last3 = &int[len - 3..];
    let rest = &int[..len - 3];
    let mut out = String::new();
    let rem = rest.len() % 2;
    if rem > 0 {
        out.push_str(&rest[..rem]);
    }
    let mut i = rem;
    while i < rest.len() {
        if !out.is_empty() {
            out.push(',');
        }
        out.push_str(&rest[i..i + 2]);
        i += 2;
    }
    out.push(',');
    out.push_str(last3);
    out
}

fn trim_scientific(s: &str) -> String {
    let Some((mant, exp)) = s.split_once('e') else {
        return s.to_string();
    };
    let mut mant = mant.to_string();
    if mant.contains('.') {
        while mant.ends_with('0') {
            mant.pop();
        }
        if mant.ends_with('.') {
            mant.pop();
        }
    }
    format!("{mant}e{exp}")
}

/// Format a number for display with up to 6 significant decimals and either
/// international (1,234,567.5) or Lakh/Crore (12,34,567.5) grouping.
pub fn format_number(value: f64, lakh: bool) -> String {
    if value.is_nan() {
        return "Error".to_string();
    }
    if value.is_infinite() {
        return if value.is_sign_positive() {
            "∞"
        } else {
            "-∞"
        }
        .to_string();
    }
    if value == 0.0 {
        return "0".to_string();
    }
    let abs = value.abs();
    if abs >= 1e15 || abs < 1e-9 {
        return trim_scientific(&format!("{value:.6e}"));
    }
    let decimals: usize = if abs >= 1e12 { 2 } else { 6 };
    let factor = 10f64.powi(decimals as i32);
    let rounded = (abs * factor).round() / factor;
    if rounded == 0.0 {
        return "0".to_string();
    }
    let s = format!("{rounded:.decimals$}");
    let (int_part, frac_part) = s.split_once('.').unwrap_or((s.as_str(), ""));
    let frac = frac_part.trim_end_matches('0');
    let mut out = String::new();
    if value < 0.0 {
        out.push('-');
    }
    out.push_str(&group_digits(int_part, lakh));
    if !frac.is_empty() {
        out.push('.');
        out.push_str(frac);
    }
    out
}

/// Fixed-decimal formatter used by currency and money screens.
pub fn format_fixed(value: f64, decimals: usize, lakh: bool) -> String {
    if !value.is_finite() {
        return format_number(value, lakh);
    }
    let factor = 10f64.powi(decimals as i32);
    let rounded = (value.abs() * factor).round() / factor;
    let s = format!("{rounded:.decimals$}");
    let (int_part, frac_part) = s.split_once('.').unwrap_or((s.as_str(), ""));
    let mut out = String::new();
    if value < 0.0 && rounded != 0.0 {
        out.push('-');
    }
    out.push_str(&group_digits(int_part, lakh));
    if decimals > 0 {
        out.push('.');
        out.push_str(frac_part);
    }
    out
}

pub fn parse_number(s: &str) -> Option<f64> {
    let cleaned: String = s
        .chars()
        .filter(|c| !c.is_whitespace() && *c != ',')
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    cleaned.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Parse while typing: partial inputs such as "" or "12." are treated as their
/// best numeric value so live converters keep updating.
pub fn parse_lenient(s: &str) -> f64 {
    parse_number(s).unwrap_or(0.0)
}

/// Append a digit / decimal point to a numeric input string with sanity guards.
pub fn push_digit(buf: &mut String, key: char) {
    if key.is_ascii_digit() {
        let max_digits = 12;
        let digits = buf.chars().filter(|c| c.is_ascii_digit()).count();
        if digits >= max_digits && !(buf.starts_with('-') && digits == max_digits && buf.len() <= 1)
        {
            let last_is_decimal = buf.contains('.');
            if !last_is_decimal || buf.split('.').nth(1).map(|f| f.len() >= 6).unwrap_or(false) {
                return;
            }
        }
        if buf == "0" {
            buf.clear();
        } else if buf == "-0" {
            *buf = "-".to_string();
        }
        buf.push(key);
    } else if key == '.' {
        if !buf.contains('.') {
            if buf.is_empty() || buf == "-" {
                buf.push('0');
            }
            buf.push('.');
        }
    }
}

pub fn pop_digit(buf: &mut String) {
    buf.pop();
}

// ---------------------------------------------------------------------------
// Expression evaluator + step solver
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum EvalError {
    Empty,
    UnexpectedCharacter(char),
    UnexpectedEnd,
    UnexpectedToken(String),
    UnknownIdentifier(String),
    MissingParen,
    DivisionByZero,
    DomainError,
    Overflow,
}

impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvalError::Empty => write!(f, "Enter an expression"),
            EvalError::UnexpectedCharacter(c) => write!(f, "Unexpected character '{c}'"),
            EvalError::UnexpectedEnd => write!(f, "Incomplete expression"),
            EvalError::UnexpectedToken(t) => write!(f, "Unexpected token '{t}'"),
            EvalError::UnknownIdentifier(s) => write!(f, "Unknown name '{s}'"),
            EvalError::MissingParen => write!(f, "Unbalanced parentheses"),
            EvalError::DivisionByZero => write!(f, "Division by zero"),
            EvalError::DomainError => write!(f, "Result is undefined"),
            EvalError::Overflow => write!(f, "Number is too large"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Percent,
    Bang,
    LParen,
    RParen,
}

fn normalize_expr(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '×' | '·' | '∗' => out.push('*'),
            '÷' | '∕' => out.push('/'),
            '−' | '–' | '—' => out.push('-'),
            '％' => out.push('%'),
            '（' => out.push('('),
            '）' => out.push(')'),
            '，' => out.push(','),
            '\u{00a0}' | '\u{202f}' => out.push(' '),
            other => out.push(other),
        }
    }
    out
}

fn tokenize(input: &str) -> Result<Vec<Tok>, EvalError> {
    let s = normalize_expr(input);
    let chars: Vec<char> = s.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() || c == ',' {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            // Thousands separators inside a number ("12,450") are dropped.
            let mut text = String::new();
            let mut seen_dot = false;
            while i < chars.len() {
                let d = chars[i];
                if d.is_ascii_digit() {
                    text.push(d);
                    i += 1;
                } else if d == ','
                    && !text.is_empty()
                    && i + 1 < chars.len()
                    && chars[i + 1].is_ascii_digit()
                {
                    i += 1;
                } else if d == '.' && !seen_dot {
                    seen_dot = true;
                    text.push('.');
                    i += 1;
                } else {
                    break;
                }
            }
            let value: f64 = text
                .parse()
                .map_err(|_| EvalError::UnexpectedToken(text.clone()))?;
            if !value.is_finite() {
                return Err(EvalError::Overflow);
            }
            toks.push(Tok::Num(value));
            continue;
        }
        if c.is_alphabetic() {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            toks.push(Tok::Ident(text.to_ascii_lowercase()));
            continue;
        }
        let tok = match c {
            '+' => Tok::Plus,
            '-' => Tok::Minus,
            '*' => Tok::Star,
            '/' => Tok::Slash,
            '^' => Tok::Caret,
            '%' => Tok::Percent,
            '!' => Tok::Bang,
            '(' => Tok::LParen,
            ')' => Tok::RParen,
            'π' => {
                toks.push(Tok::Ident("pi".to_string()));
                i += 1;
                continue;
            }
            '√' => {
                toks.push(Tok::Ident("sqrt".to_string()));
                i += 1;
                continue;
            }
            '²' => {
                toks.push(Tok::Caret);
                toks.push(Tok::Num(2.0));
                i += 1;
                continue;
            }
            other => return Err(EvalError::UnexpectedCharacter(other)),
        };
        toks.push(tok);
        i += 1;
    }
    Ok(toks)
}

#[derive(Debug, Clone)]
enum Node {
    Num(f64),
    UnaryNeg(Box<Node>),
    Percent(Box<Node>),
    Factorial(Box<Node>),
    Func(String, Box<Node>),
    Binary(char, Box<Node>, Box<Node>),
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_expr(&mut self) -> Result<Node, EvalError> {
        let mut left = self.parse_term()?;
        loop {
            match self.peek() {
                Some(Tok::Plus) => {
                    self.next();
                    let right = self.parse_term()?;
                    left = Node::Binary('+', Box::new(left), Box::new(right));
                }
                Some(Tok::Minus) => {
                    self.next();
                    let right = self.parse_term()?;
                    left = Node::Binary('-', Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Node, EvalError> {
        let mut left = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Tok::Star) => {
                    self.next();
                    let right = self.parse_unary()?;
                    left = Node::Binary('*', Box::new(left), Box::new(right));
                }
                Some(Tok::Slash) => {
                    self.next();
                    let right = self.parse_unary()?;
                    left = Node::Binary('/', Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Node, EvalError> {
        match self.peek() {
            Some(Tok::Minus) => {
                self.next();
                Ok(Node::UnaryNeg(Box::new(self.parse_unary()?)))
            }
            Some(Tok::Plus) => {
                self.next();
                self.parse_unary()
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Node, EvalError> {
        let base = self.parse_postfix()?;
        if matches!(self.peek(), Some(Tok::Caret)) {
            self.next();
            let exp = self.parse_unary()?;
            Ok(Node::Binary('^', Box::new(base), Box::new(exp)))
        } else {
            Ok(base)
        }
    }

    fn parse_postfix(&mut self) -> Result<Node, EvalError> {
        let mut node = self.parse_primary()?;
        loop {
            match self.peek() {
                Some(Tok::Percent) => {
                    self.next();
                    node = Node::Percent(Box::new(node));
                }
                Some(Tok::Bang) => {
                    self.next();
                    node = Node::Factorial(Box::new(node));
                }
                _ => break,
            }
        }
        Ok(node)
    }

    fn parse_primary(&mut self) -> Result<Node, EvalError> {
        match self.next() {
            Some(Tok::Num(n)) => Ok(Node::Num(n)),
            Some(Tok::LParen) => {
                let inner = self.parse_expr()?;
                match self.next() {
                    Some(Tok::RParen) => Ok(inner),
                    _ => Err(EvalError::MissingParen),
                }
            }
            Some(Tok::Ident(name)) => {
                if matches!(self.peek(), Some(Tok::LParen)) {
                    self.next();
                    let arg = self.parse_expr()?;
                    match self.next() {
                        Some(Tok::RParen) => Ok(Node::Func(name, Box::new(arg))),
                        _ => Err(EvalError::MissingParen),
                    }
                } else {
                    match name.as_str() {
                        "pi" | "π" => Ok(Node::Num(std::f64::consts::PI)),
                        "e" => Ok(Node::Num(std::f64::consts::E)),
                        "tau" => Ok(Node::Num(std::f64::consts::TAU)),
                        _ => Err(EvalError::UnknownIdentifier(name)),
                    }
                }
            }
            Some(tok) => Err(EvalError::UnexpectedToken(format!("{tok:?}"))),
            None => Err(EvalError::UnexpectedEnd),
        }
    }
}

fn parse_ast(input: &str) -> Result<Node, EvalError> {
    let toks = tokenize(input)?;
    if toks.is_empty() {
        return Err(EvalError::Empty);
    }
    let mut parser = Parser { toks, pos: 0 };
    let node = parser.parse_expr()?;
    if parser.pos < parser.toks.len() {
        return Err(EvalError::UnexpectedToken(
            parser
                .toks
                .get(parser.pos)
                .map(|t| format!("{t:?}"))
                .unwrap_or_default(),
        ));
    }
    Ok(node)
}

fn factorial(n: f64) -> Result<f64, EvalError> {
    if n < 0.0 || n.fract() != 0.0 || n > 170.0 {
        return Err(EvalError::DomainError);
    }
    let mut acc = 1.0;
    let count = n as u32;
    for i in 2..=count {
        acc *= f64::from(i);
    }
    Ok(acc)
}

fn apply_func(name: &str, x: f64) -> Result<f64, EvalError> {
    let out = match name {
        "sin" => x.sin(),
        "cos" => x.cos(),
        "tan" => x.tan(),
        "asin" => {
            if !(-1.0..=1.0).contains(&x) {
                return Err(EvalError::DomainError);
            }
            x.asin()
        }
        "acos" => {
            if !(-1.0..=1.0).contains(&x) {
                return Err(EvalError::DomainError);
            }
            x.acos()
        }
        "atan" => x.atan(),
        // Degree-mode trig helpers used by the calculator's DEG toggle.
        "sind" => x.to_radians().sin(),
        "cosd" => x.to_radians().cos(),
        "tand" => x.to_radians().tan(),
        "asind" => {
            if !(-1.0..=1.0).contains(&x) {
                return Err(EvalError::DomainError);
            }
            x.asin().to_degrees()
        }
        "acosd" => {
            if !(-1.0..=1.0).contains(&x) {
                return Err(EvalError::DomainError);
            }
            x.acos().to_degrees()
        }
        "atand" => x.atan().to_degrees(),
        "sinh" => x.sinh(),
        "cosh" => x.cosh(),
        "tanh" => x.tanh(),
        "ln" => {
            if x <= 0.0 {
                return Err(EvalError::DomainError);
            }
            x.ln()
        }
        "log" => {
            if x <= 0.0 {
                return Err(EvalError::DomainError);
            }
            x.log10()
        }
        "sqrt" => {
            if x < 0.0 {
                return Err(EvalError::DomainError);
            }
            x.sqrt()
        }
        "cbrt" => x.cbrt(),
        "abs" => x.abs(),
        "exp" => x.exp(),
        "round" => x.round(),
        "floor" => x.floor(),
        "ceil" => x.ceil(),
        _ => return Err(EvalError::UnknownIdentifier(name.to_string())),
    };
    if out.is_finite() {
        Ok(out)
    } else {
        Err(EvalError::Overflow)
    }
}

fn finite(v: f64) -> Result<f64, EvalError> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(EvalError::Overflow)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SolveStep {
    pub title: String,
    pub detail: String,
}

fn op_symbol(op: char) -> &'static str {
    match op {
        '+' => "+",
        '-' => "−",
        '*' => "×",
        '/' => "÷",
        '^' => "^",
        _ => "?",
    }
}

fn step_title(op: char) -> &'static str {
    match op {
        '*' => "Multiply left to right",
        '/' => "Divide before addition",
        '+' => "Add remaining terms",
        '-' => "Subtract remaining terms",
        '^' => "Evaluate the power",
        _ => "Evaluate",
    }
}

fn eval_node(
    node: &Node,
    lakh: bool,
    mut steps: Option<&mut Vec<SolveStep>>,
) -> Result<f64, EvalError> {
    match node {
        Node::Num(n) => Ok(*n),
        Node::UnaryNeg(inner) => {
            let v = eval_node(inner, lakh, steps.as_deref_mut())?;
            Ok(-v)
        }
        Node::Percent(inner) => {
            let v = eval_node(inner, lakh, steps.as_deref_mut())?;
            Ok(v / 100.0)
        }
        Node::Factorial(inner) => {
            let v = eval_node(inner, lakh, steps.as_deref_mut())?;
            let out = factorial(v)?;
            Ok(out)
        }
        Node::Func(name, inner) => {
            let v = eval_node(inner, lakh, steps.as_deref_mut())?;
            let out = apply_func(name, v)?;
            if let Some(steps) = steps.as_deref_mut() {
                steps.push(SolveStep {
                    title: format!("Evaluate {name}"),
                    detail: format!(
                        "{name}({}) = {}",
                        format_number(v, lakh),
                        format_number(out, lakh)
                    ),
                });
            }
            Ok(out)
        }
        Node::Binary(op, left, right) => {
            let lv = eval_node(left, lakh, steps.as_deref_mut())?;
            let rv_raw = eval_node(right, lakh, steps.as_deref_mut())?;
            let is_percent = matches!(right.as_ref(), Node::Percent(_));
            let rv = if is_percent && matches!(op, '+' | '-') {
                lv * rv_raw
            } else {
                rv_raw
            };
            let out = match op {
                '+' => finite(lv + rv)?,
                '-' => finite(lv - rv)?,
                '*' => finite(lv * rv)?,
                '/' => {
                    if rv == 0.0 {
                        return Err(EvalError::DivisionByZero);
                    }
                    finite(lv / rv)?
                }
                '^' => {
                    let p = lv.powf(rv);
                    if !p.is_finite() {
                        return Err(EvalError::Overflow);
                    }
                    p
                }
                _ => return Err(EvalError::UnexpectedToken(op.to_string())),
            };
            if let Some(steps) = steps {
                let detail = if is_percent && matches!(op, '+' | '-') {
                    format!(
                        "{} {} {}% = {}",
                        format_number(lv, lakh),
                        op_symbol(*op),
                        format_number(rv_raw * 100.0, lakh),
                        format_number(out, lakh)
                    )
                } else {
                    format!(
                        "{} {} {} = {}",
                        format_number(lv, lakh),
                        op_symbol(*op),
                        format_number(rv, lakh),
                        format_number(out, lakh)
                    )
                };
                steps.push(SolveStep {
                    title: step_title(*op).to_string(),
                    detail,
                });
            }
            Ok(out)
        }
    }
}

pub fn evaluate(input: &str) -> Result<f64, EvalError> {
    let ast = parse_ast(input)?;
    eval_node(&ast, false, None)
}

pub fn evaluate_lakh(input: &str, lakh: bool) -> Result<f64, EvalError> {
    let ast = parse_ast(input)?;
    eval_node(&ast, lakh, None)
}

pub fn solve_steps(input: &str, lakh: bool) -> Result<(Vec<SolveStep>, f64), EvalError> {
    let ast = parse_ast(input)?;
    let mut steps = Vec::new();
    let result = eval_node(&ast, lakh, Some(&mut steps))?;
    Ok((steps, result))
}

// ---------------------------------------------------------------------------
// Unit converters
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct Unit {
    pub name: &'static str,
    pub symbol: &'static str,
    /// Multiplier to the category's base unit.
    pub factor: f64,
}

pub fn unit_label(unit: &Unit) -> String {
    if unit.name.is_empty() {
        unit.symbol.to_string()
    } else {
        format!("{} ({})", unit.name, unit.symbol)
    }
}

pub fn convert_units(value: f64, from: &Unit, to: &Unit) -> f64 {
    if to.factor == 0.0 {
        return f64::NAN;
    }
    value * from.factor / to.factor
}

pub const LENGTH_UNITS: &[Unit] = &[
    Unit {
        name: "Meter",
        symbol: "m",
        factor: 1.0,
    },
    Unit {
        name: "Kilometer",
        symbol: "km",
        factor: 1000.0,
    },
    Unit {
        name: "Centimeter",
        symbol: "cm",
        factor: 0.01,
    },
    Unit {
        name: "Millimeter",
        symbol: "mm",
        factor: 0.001,
    },
    Unit {
        name: "Inch",
        symbol: "in",
        factor: 0.0254,
    },
    Unit {
        name: "Foot",
        symbol: "ft",
        factor: 0.3048,
    },
    Unit {
        name: "Yard",
        symbol: "yd",
        factor: 0.9144,
    },
    Unit {
        name: "Mile",
        symbol: "mi",
        factor: 1609.344,
    },
    Unit {
        name: "Nautical mile",
        symbol: "nmi",
        factor: 1852.0,
    },
];

pub const MASS_UNITS: &[Unit] = &[
    Unit {
        name: "Kilogram",
        symbol: "kg",
        factor: 1.0,
    },
    Unit {
        name: "Gram",
        symbol: "g",
        factor: 0.001,
    },
    Unit {
        name: "Milligram",
        symbol: "mg",
        factor: 1e-6,
    },
    Unit {
        name: "Tonne",
        symbol: "t",
        factor: 1000.0,
    },
    Unit {
        name: "Pound",
        symbol: "lb",
        factor: 0.45359237,
    },
    Unit {
        name: "Ounce",
        symbol: "oz",
        factor: 0.028349523125,
    },
    Unit {
        name: "Stone",
        symbol: "st",
        factor: 6.35029318,
    },
];

pub const AREA_UNITS: &[Unit] = &[
    Unit {
        name: "Square meter",
        symbol: "m²",
        factor: 1.0,
    },
    Unit {
        name: "Square kilometer",
        symbol: "km²",
        factor: 1_000_000.0,
    },
    Unit {
        name: "Square foot",
        symbol: "ft²",
        factor: 0.09290304,
    },
    Unit {
        name: "Square yard",
        symbol: "yd²",
        factor: 0.83612736,
    },
    Unit {
        name: "Acre",
        symbol: "ac",
        factor: 4046.8564224,
    },
    Unit {
        name: "Hectare",
        symbol: "ha",
        factor: 10_000.0,
    },
    Unit {
        name: "Square mile",
        symbol: "mi²",
        factor: 2_589_988.110336,
    },
    Unit {
        name: "Katha (BD)",
        symbol: "katha",
        factor: 66.8901888,
    },
    Unit {
        name: "Decimal (BD)",
        symbol: "decimal",
        factor: 40.468564224,
    },
];

pub const TIME_UNITS: &[Unit] = &[
    Unit {
        name: "Second",
        symbol: "s",
        factor: 1.0,
    },
    Unit {
        name: "Millisecond",
        symbol: "ms",
        factor: 0.001,
    },
    Unit {
        name: "Minute",
        symbol: "min",
        factor: 60.0,
    },
    Unit {
        name: "Hour",
        symbol: "h",
        factor: 3600.0,
    },
    Unit {
        name: "Day",
        symbol: "d",
        factor: 86_400.0,
    },
    Unit {
        name: "Week",
        symbol: "wk",
        factor: 604_800.0,
    },
    Unit {
        name: "Month (30 d)",
        symbol: "mo",
        factor: 2_592_000.0,
    },
    Unit {
        name: "Year (365 d)",
        symbol: "yr",
        factor: 31_536_000.0,
    },
];

pub const DATA_UNITS: &[Unit] = &[
    Unit {
        name: "Byte",
        symbol: "B",
        factor: 1.0,
    },
    Unit {
        name: "Bit",
        symbol: "b",
        factor: 0.125,
    },
    Unit {
        name: "Kilobyte",
        symbol: "KB",
        factor: 1_000.0,
    },
    Unit {
        name: "Megabyte",
        symbol: "MB",
        factor: 1_000_000.0,
    },
    Unit {
        name: "Gigabyte",
        symbol: "GB",
        factor: 1_000_000_000.0,
    },
    Unit {
        name: "Terabyte",
        symbol: "TB",
        factor: 1_000_000_000_000.0,
    },
    Unit {
        name: "Kibibyte",
        symbol: "KiB",
        factor: 1024.0,
    },
    Unit {
        name: "Mebibyte",
        symbol: "MiB",
        factor: 1_048_576.0,
    },
    Unit {
        name: "Gibibyte",
        symbol: "GiB",
        factor: 1_073_741_824.0,
    },
    Unit {
        name: "Tebibyte",
        symbol: "TiB",
        factor: 1_099_511_627_776.0,
    },
];

pub const VOLUME_UNITS: &[Unit] = &[
    Unit {
        name: "Liter",
        symbol: "L",
        factor: 1.0,
    },
    Unit {
        name: "Milliliter",
        symbol: "mL",
        factor: 0.001,
    },
    Unit {
        name: "Cubic meter",
        symbol: "m³",
        factor: 1000.0,
    },
    Unit {
        name: "Teaspoon (US)",
        symbol: "tsp",
        factor: 0.00492892159375,
    },
    Unit {
        name: "Tablespoon (US)",
        symbol: "tbsp",
        factor: 0.01478676478125,
    },
    Unit {
        name: "Fluid ounce (US)",
        symbol: "fl oz",
        factor: 0.0295735295625,
    },
    Unit {
        name: "Cup (US)",
        symbol: "cup",
        factor: 0.2365882365,
    },
    Unit {
        name: "Pint (US)",
        symbol: "pt",
        factor: 0.473176473,
    },
    Unit {
        name: "Quart (US)",
        symbol: "qt",
        factor: 0.946352946,
    },
    Unit {
        name: "Gallon (US)",
        symbol: "gal",
        factor: 3.785411784,
    },
];

pub const SPEED_UNITS: &[Unit] = &[
    Unit {
        name: "Meter/second",
        symbol: "m/s",
        factor: 1.0,
    },
    Unit {
        name: "Kilometer/hour",
        symbol: "km/h",
        factor: 0.2777777777777778,
    },
    Unit {
        name: "Mile/hour",
        symbol: "mph",
        factor: 0.44704,
    },
    Unit {
        name: "Knot",
        symbol: "kn",
        factor: 0.5144444444444445,
    },
    Unit {
        name: "Foot/second",
        symbol: "ft/s",
        factor: 0.3048,
    },
];

pub const TEMPERATURE_UNITS: &[Unit] = &[
    Unit {
        name: "Celsius",
        symbol: "°C",
        factor: 1.0,
    },
    Unit {
        name: "Fahrenheit",
        symbol: "°F",
        factor: 1.0,
    },
    Unit {
        name: "Kelvin",
        symbol: "K",
        factor: 1.0,
    },
];

/// Convert between Celsius (0), Fahrenheit (1) and Kelvin (2).
pub fn convert_temperature(value: f64, from: usize, to: usize) -> f64 {
    let celsius = match from {
        0 => value,
        1 => (value - 32.0) * 5.0 / 9.0,
        2 => value - 273.15,
        _ => f64::NAN,
    };
    match to {
        0 => celsius,
        1 => celsius * 9.0 / 5.0 + 32.0,
        2 => celsius + 273.15,
        _ => f64::NAN,
    }
}

// ---------------------------------------------------------------------------
// Currency (offline table, BDT base)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CurrencyInfo {
    pub code: String,
    pub name: String,
    pub symbol: String,
    /// Indicative BDT value of one unit of this currency.
    pub bdt_per_unit: f64,
}

pub const DEFAULT_USD_BDT: f64 = 122.0;

/// Offline, editable indicative rates. BDT is the base (1.0).
pub fn default_currencies() -> Vec<CurrencyInfo> {
    let rows: &[(&str, &str, &str, f64)] = &[
        ("BDT", "Bangladeshi Taka", "৳", 1.0),
        ("USD", "US Dollar", "$", DEFAULT_USD_BDT),
        ("EUR", "Euro", "€", 132.0),
        ("GBP", "British Pound", "£", 155.0),
        ("INR", "Indian Rupee", "₹", 1.42),
        ("SAR", "Saudi Riyal", "﷼", 32.5),
        ("AED", "UAE Dirham", "د.إ", 33.2),
        ("MYR", "Malaysian Ringgit", "RM", 27.5),
        ("JPY", "Japanese Yen", "¥", 0.80),
        ("CNY", "Chinese Yuan", "¥", 17.0),
        ("SGD", "Singapore Dollar", "S$", 90.5),
        ("CAD", "Canadian Dollar", "C$", 88.0),
        ("AUD", "Australian Dollar", "A$", 80.0),
        ("QAR", "Qatari Riyal", "ر.ق", 33.5),
        ("KWD", "Kuwaiti Dinar", "د.ك", 398.0),
        ("OMR", "Omani Rial", "ر.ع.", 317.0),
    ];
    rows.iter()
        .map(|(code, name, symbol, rate)| CurrencyInfo {
            code: (*code).to_string(),
            name: (*name).to_string(),
            symbol: (*symbol).to_string(),
            bdt_per_unit: *rate,
        })
        .collect()
}

pub fn currencies_with_overrides(overrides: &BTreeMap<String, f64>) -> Vec<CurrencyInfo> {
    let mut list = default_currencies();
    for c in &mut list {
        if let Some(rate) = overrides.get(&c.code) {
            if rate.is_finite() && *rate > 0.0 {
                c.bdt_per_unit = *rate;
            }
        }
    }
    list
}

/// Convert using BDT-per-unit rates. Returns None for non-positive rates.
pub fn convert_currency(amount: f64, from_bdt_per_unit: f64, to_bdt_per_unit: f64) -> Option<f64> {
    if from_bdt_per_unit <= 0.0 || to_bdt_per_unit <= 0.0 {
        return None;
    }
    Some(amount * from_bdt_per_unit / to_bdt_per_unit)
}

// ---------------------------------------------------------------------------
// BMI, Land, EMI, Discount, Bill split
// ---------------------------------------------------------------------------

pub fn bmi(weight_kg: f64, height_cm: f64) -> Option<f64> {
    if weight_kg <= 0.0 || height_cm <= 0.0 {
        return None;
    }
    let m = height_cm / 100.0;
    let value = weight_kg / (m * m);
    if value.is_finite() {
        Some(value)
    } else {
        None
    }
}

pub fn bmi_category(value: f64) -> &'static str {
    if value < 18.5 {
        "Underweight"
    } else if value < 25.0 {
        "Normal"
    } else if value < 30.0 {
        "Overweight"
    } else {
        "Obese"
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LandConfig {
    pub katha_sqft: f64,
    pub bigha_katha: f64,
    pub decimal_sqft: f64,
}

impl Default for LandConfig {
    fn default() -> Self {
        Self {
            katha_sqft: 720.0,
            bigha_katha: 20.0,
            decimal_sqft: 435.6,
        }
    }
}

pub const LAND_UNITS: &[&str] = &["Decimal", "Katha", "Bigha", "Sq. Foot"];

/// Size of one unit in square feet.
pub fn land_unit_sqft(unit: usize, cfg: LandConfig) -> f64 {
    let katha = if cfg.katha_sqft > 0.0 {
        cfg.katha_sqft
    } else {
        720.0
    };
    let bigha_katha = if cfg.bigha_katha > 0.0 {
        cfg.bigha_katha
    } else {
        20.0
    };
    let decimal = if cfg.decimal_sqft > 0.0 {
        cfg.decimal_sqft
    } else {
        435.6
    };
    match unit {
        0 => decimal,
        1 => katha,
        2 => katha * bigha_katha,
        3 => 1.0,
        _ => 1.0,
    }
}

pub fn land_convert(value: f64, from: usize, to: usize, cfg: LandConfig) -> f64 {
    value * land_unit_sqft(from, cfg) / land_unit_sqft(to, cfg)
}

pub fn land_in_sqft(value: f64, unit: usize, cfg: LandConfig) -> f64 {
    value * land_unit_sqft(unit, cfg)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmiResult {
    pub monthly: f64,
    pub total_payment: f64,
    pub total_interest: f64,
}

pub fn emi(principal: f64, annual_rate_percent: f64, months: u32) -> Option<EmiResult> {
    if principal < 0.0 || annual_rate_percent < 0.0 || months == 0 {
        return None;
    }
    let n = f64::from(months);
    let r = annual_rate_percent / 12.0 / 100.0;
    let monthly = if r == 0.0 {
        principal / n
    } else {
        let growth = (1.0 + r).powf(n);
        principal * r * growth / (growth - 1.0)
    };
    if !monthly.is_finite() {
        return None;
    }
    let total_payment = monthly * n;
    Some(EmiResult {
        monthly,
        total_payment,
        total_interest: total_payment - principal,
    })
}

pub fn discount(price: f64, percent: f64) -> Option<(f64, f64)> {
    if price < 0.0 || percent < 0.0 || percent > 100.0 {
        return None;
    }
    let saved = price * percent / 100.0;
    Some((price - saved, saved))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BillSplitResult {
    pub tip: f64,
    pub total: f64,
    pub per_person: f64,
}

pub fn bill_split(total: f64, people: u32, tip_percent: f64) -> Option<BillSplitResult> {
    if total < 0.0 || tip_percent < 0.0 || people == 0 {
        return None;
    }
    let tip = total * tip_percent / 100.0;
    let grand = total + tip;
    Some(BillSplitResult {
        tip,
        total: grand,
        per_person: grand / f64::from(people),
    })
}

// ---------------------------------------------------------------------------
// Bangladesh UGC GPA (4.00 scale)
// ---------------------------------------------------------------------------

pub const UGC_GRADES: &[(&str, f64, &str)] = &[
    ("A+", 4.00, "80–100"),
    ("A", 3.75, "75–79"),
    ("A-", 3.50, "70–74"),
    ("B+", 3.25, "65–69"),
    ("B", 3.00, "60–64"),
    ("B-", 2.75, "55–59"),
    ("C+", 2.50, "50–54"),
    ("C", 2.25, "45–49"),
    ("D", 2.00, "40–44"),
    ("F", 0.00, "Below 40"),
];

pub fn grade_point(letter: &str) -> Option<f64> {
    UGC_GRADES
        .iter()
        .find(|(g, _, _)| g.eq_ignore_ascii_case(letter.trim()))
        .map(|(_, p, _)| *p)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Course {
    pub name: String,
    pub credits: f64,
    pub grade: String,
}

impl Course {
    pub fn new(name: &str, credits: f64, grade: &str) -> Self {
        Self {
            name: name.to_string(),
            credits,
            grade: grade.to_string(),
        }
    }
}

/// Credit-weighted GPA on the Bangladesh UGC 4.00 scale.
pub fn gpa(courses: &[Course]) -> Option<f64> {
    let mut total_points = 0.0;
    let mut total_credits = 0.0;
    for c in courses {
        if !c.credits.is_finite() || c.credits <= 0.0 {
            continue;
        }
        let point = grade_point(&c.grade)?;
        total_points += point * c.credits;
        total_credits += c.credits;
    }
    if total_credits <= 0.0 {
        return None;
    }
    let value = total_points / total_credits;
    if value.is_finite() {
        Some(value)
    } else {
        None
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedSemester {
    pub name: String,
    pub credits: f64,
    pub gpa: f64,
    pub courses: Vec<Course>,
}

/// Cumulative GPA across every saved semester, weighted by semester credits.
pub fn cgpa(semesters: &[SavedSemester]) -> Option<f64> {
    let mut total_points = 0.0;
    let mut total_credits = 0.0;
    for s in semesters {
        if !s.credits.is_finite() || s.credits <= 0.0 || !s.gpa.is_finite() {
            continue;
        }
        total_points += s.credits * s.gpa;
        total_credits += s.credits;
    }
    if total_credits <= 0.0 {
        return None;
    }
    Some(total_points / total_credits)
}

// ---------------------------------------------------------------------------
// Cash counter, Zakat, Amount in words, Password entropy
// ---------------------------------------------------------------------------

pub const DENOMINATIONS: [u32; 10] = [1000, 500, 200, 100, 50, 20, 10, 5, 2, 1];

pub fn cash_totals(counts: &[u32; 10]) -> (u32, u64) {
    let mut notes: u32 = 0;
    let mut total: u64 = 0;
    for (i, c) in counts.iter().enumerate() {
        let n = *c;
        notes = notes.saturating_add(n);
        total = total.saturating_add(u64::from(DENOMINATIONS[i]) * u64::from(n));
    }
    (notes, total)
}

pub fn zakat_net(cash: f64, gold: f64, silver: f64, business: f64, debts: f64) -> f64 {
    let gross = cash + gold + silver + business;
    (gross - debts).max(0.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZakatResult {
    pub net_assets: f64,
    pub nisab: f64,
    pub eligible: bool,
    pub due: f64,
}

pub fn zakat(
    cash: f64,
    gold: f64,
    silver: f64,
    business: f64,
    debts: f64,
    nisab: f64,
) -> ZakatResult {
    let net = zakat_net(cash, gold, silver, business, debts);
    let nisab = nisab.max(0.0);
    let eligible = nisab > 0.0 && net >= nisab;
    ZakatResult {
        net_assets: net,
        nisab,
        eligible,
        due: if eligible { net * 0.025 } else { 0.0 },
    }
}

const ONES: [&str; 20] = [
    "Zero",
    "One",
    "Two",
    "Three",
    "Four",
    "Five",
    "Six",
    "Seven",
    "Eight",
    "Nine",
    "Ten",
    "Eleven",
    "Twelve",
    "Thirteen",
    "Fourteen",
    "Fifteen",
    "Sixteen",
    "Seventeen",
    "Eighteen",
    "Nineteen",
];
const TENS: [&str; 10] = [
    "", "", "Twenty", "Thirty", "Forty", "Fifty", "Sixty", "Seventy", "Eighty", "Ninety",
];

fn two_digits(n: u64) -> String {
    if n < 20 {
        return ONES[n as usize].to_string();
    }
    let t = (n / 10) as usize;
    let o = n % 10;
    if o == 0 {
        TENS[t].to_string()
    } else {
        format!("{}-{}", TENS[t], ONES[o as usize])
    }
}

fn three_digits(n: u64) -> String {
    let h = n / 100;
    let rem = n % 100;
    if h > 0 && rem > 0 {
        format!("{} Hundred {}", ONES[h as usize], two_digits(rem))
    } else if h > 0 {
        format!("{} Hundred", ONES[h as usize])
    } else {
        two_digits(rem)
    }
}

fn words_indian(n: u64) -> String {
    if n == 0 {
        return "Zero".to_string();
    }
    let arab = (n / 1_000_000_000) % 1000;
    let crore = (n / 10_000_000) % 100;
    let lakh = (n / 100_000) % 100;
    let thousand = (n / 1_000) % 100;
    let rest = n % 1_000;
    let mut parts = Vec::new();
    if arab > 0 {
        parts.push(format!("{} Arab", three_digits(arab)));
    }
    if crore > 0 {
        parts.push(format!("{} Crore", two_digits(crore)));
    }
    if lakh > 0 {
        parts.push(format!("{} Lakh", two_digits(lakh)));
    }
    if thousand > 0 {
        parts.push(format!("{} Thousand", two_digits(thousand)));
    }
    if rest > 0 {
        parts.push(three_digits(rest));
    }
    parts.join(" ")
}

fn words_international(n: u64) -> String {
    if n == 0 {
        return "Zero".to_string();
    }
    let billion = (n / 1_000_000_000) % 1000;
    let million = (n / 1_000_000) % 1000;
    let thousand = (n / 1_000) % 1000;
    let rest = n % 1_000;
    let mut parts = Vec::new();
    if billion > 0 {
        parts.push(format!("{} Billion", three_digits(billion)));
    }
    if million > 0 {
        parts.push(format!("{} Million", three_digits(million)));
    }
    if thousand > 0 {
        parts.push(format!("{} Thousand", three_digits(thousand)));
    }
    if rest > 0 {
        parts.push(three_digits(rest));
    }
    parts.join(" ")
}

/// Convert an amount to English words. `lakh` selects the Indian numbering
/// system (Lakh/Crore) or the international Million/Billion system.
pub fn amount_in_words(amount: f64, lakh: bool) -> String {
    if !amount.is_finite() {
        return "Invalid amount".to_string();
    }
    let negative = amount < 0.0;
    let abs = amount.abs();
    if abs >= 1_000_000_000_000.0 {
        return "Amount too large".to_string();
    }
    let cents = (abs * 100.0).round() as u64;
    let taka = cents / 100;
    let paisa = cents % 100;
    let whole = if lakh {
        words_indian(taka)
    } else {
        words_international(taka)
    };
    let mut out = String::new();
    if negative && cents > 0 {
        out.push_str("Minus ");
    }
    out.push_str(&whole);
    out.push_str(" Taka");
    if paisa > 0 {
        out.push_str(" and ");
        out.push_str(&two_digits(paisa));
        out.push_str(" Paisa");
    } else {
        out.push_str(" Only");
    }
    out
}

pub fn charset_size(password: &str) -> u32 {
    let mut pool = 0u32;
    if password.chars().any(|c| c.is_ascii_lowercase()) {
        pool += 26;
    }
    if password.chars().any(|c| c.is_ascii_uppercase()) {
        pool += 26;
    }
    if password.chars().any(|c| c.is_ascii_digit()) {
        pool += 10;
    }
    if password
        .chars()
        .any(|c| c.is_ascii_punctuation() || c == ' ')
    {
        pool += 33;
    }
    if password.chars().any(|c| !c.is_ascii()) {
        pool += 100;
    }
    pool
}

pub fn password_entropy_bits(password: &str) -> f64 {
    let len = password.chars().count();
    if len == 0 {
        return 0.0;
    }
    let pool = charset_size(password);
    if pool == 0 {
        return 0.0;
    }
    (len as f64) * f64::from(pool).log2()
}

pub fn password_strength(bits: f64) -> (&'static str, u8) {
    if bits < 28.0 {
        ("Very weak", 1)
    } else if bits < 40.0 {
        ("Weak", 1)
    } else if bits < 60.0 {
        ("Fair", 2)
    } else if bits < 100.0 {
        ("Strong", 3)
    } else {
        ("Very strong", 4)
    }
}

const LOG10_2: f64 = 0.301_029_995_663_981_2;
const SECONDS_PER_YEAR: f64 = 31_557_600.0;

/// Average time to guess half of the keyspace, formatted with a compact unit.
pub fn crack_time_label(bits: f64, guesses_per_sec: f64) -> String {
    if bits <= 0.0 || !guesses_per_sec.is_finite() || guesses_per_sec <= 0.0 {
        return "—".to_string();
    }
    let log10_seconds = (bits - 1.0) * LOG10_2 - guesses_per_sec.log10();
    if log10_seconds < 0.0 {
        return "< 1 second".to_string();
    }
    let secs = 10f64.powf(log10_seconds);
    if secs < 60.0 {
        return if secs < 10.0 {
            format!("{secs:.1} sec")
        } else {
            format!("{:.0} sec", secs)
        };
    }
    let minutes = secs / 60.0;
    if minutes < 60.0 {
        return format!("{:.0} min", minutes);
    }
    let hours = minutes / 60.0;
    if hours < 24.0 {
        return format!("{:.0} hr", hours);
    }
    let days = hours / 24.0;
    if days < 365.0 {
        return format!("{:.0} days", days);
    }
    let log10_years = log10_seconds - SECONDS_PER_YEAR.log10();
    if log10_years < 6.0 {
        let years = 10f64.powf(log10_years);
        return format!("{} yrs", format_number(years.round(), false));
    }
    let suffixes = ["K", "M", "B", "T", "Qa", "Qi", "Sx", "Sp", "Oc", "No", "Dc"];
    let group = (log10_years / 3.0).floor();
    if group < suffixes.len() as f64 {
        let value = 10f64.powf(log10_years - group * 3.0);
        format!("{value:.1}{} yrs", suffixes[group as usize])
    } else {
        format!("10^{:.0} yrs", log10_years)
    }
}

// ---------------------------------------------------------------------------
// Hash / Base64
// ---------------------------------------------------------------------------

pub fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

pub fn base64_encode(input: &str) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(input.as_bytes())
}

pub fn base64_decode(input: &str) -> Result<String, String> {
    use base64::Engine as _;
    let cleaned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(cleaned.as_bytes())
        .map_err(|_| "Invalid Base64 input".to_string())?;
    String::from_utf8(bytes).map_err(|_| "Decoded data is not UTF-8 text".to_string())
}

pub fn sha256_hex(input: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex_encode(&hasher.finalize())
}

pub fn md5_hex(input: &str) -> String {
    use md5::{Digest, Md5};
    let mut hasher = Md5::new();
    hasher.update(input.as_bytes());
    hex_encode(&hasher.finalize())
}

// ---------------------------------------------------------------------------
// Programmer / radix tools
// ---------------------------------------------------------------------------

pub fn digit_value(c: char) -> Option<u32> {
    match c {
        '0'..='9' => Some(c as u32 - '0' as u32),
        'a'..='z' => Some(c as u32 - 'a' as u32 + 10),
        'A'..='Z' => Some(c as u32 - 'A' as u32 + 10),
        _ => None,
    }
}

pub fn format_radix(value: i64, base: u32) -> String {
    if !(2..=36).contains(&base) {
        return "—".to_string();
    }
    if value == 0 {
        return "0".to_string();
    }
    let negative = value < 0;
    let mut n = value.unsigned_abs();
    let mut digits = Vec::new();
    let b = u64::from(base);
    while n > 0 {
        let d = (n % b) as u32;
        digits.push(
            char::from_digit(d, base)
                .unwrap_or('?')
                .to_ascii_uppercase(),
        );
        n /= b;
    }
    if negative {
        digits.push('-');
    }
    digits.iter().rev().collect()
}

/// Radix formatting with a 4-bit grouping for binary (matching common programmer views).
pub fn format_radix_grouped(value: i64, base: u32) -> String {
    let s = format_radix(value, base);
    if base != 2 {
        return s;
    }
    let (sign, digits) = if let Some(rest) = s.strip_prefix('-') {
        ("-", rest)
    } else {
        ("", s.as_str())
    };
    let mut out = String::new();
    let len = digits.len();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (len - i) % 4 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    format!("{sign}{out}")
}

pub fn parse_radix(s: &str, base: u32) -> Option<i64> {
    if !(2..=36).contains(&base) {
        return None;
    }
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (negative, body) = if let Some(rest) = trimmed.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = trimmed.strip_prefix('+') {
        (false, rest)
    } else {
        (false, trimmed)
    };
    if body.is_empty() {
        return None;
    }
    let mut acc: i64 = 0;
    for ch in body.chars() {
        if ch == '_' || ch == ' ' || ch == ',' {
            continue;
        }
        let d = digit_value(ch)?;
        if d >= base {
            return None;
        }
        acc = acc
            .checked_mul(i64::from(base))?
            .checked_add(i64::from(d))?;
    }
    if negative {
        acc.checked_neg()
    } else {
        Some(acc)
    }
}

/// Evaluate an integer expression written in `base` with C-like bitwise
/// precedence and operators `| ^ & << >> + - * / % ~`.
pub fn eval_programmer(expr: &str, base: u32) -> Result<i64, EvalError> {
    let mut p = ProgParser {
        chars: expr.chars().collect(),
        pos: 0,
        base,
    };
    let v = p.parse_or()?;
    p.skip_ws();
    if p.pos < p.chars.len() {
        return Err(EvalError::UnexpectedCharacter(p.chars[p.pos]));
    }
    Ok(v)
}

struct ProgParser {
    chars: Vec<char>,
    pos: usize,
    base: u32,
}

impl ProgParser {
    fn skip_ws(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.skip_ws();
        self.chars.get(self.pos).copied()
    }

    fn consume_str(&mut self, s: &str) -> bool {
        self.skip_ws();
        let chars: Vec<char> = s.chars().collect();
        if self.pos + chars.len() <= self.chars.len()
            && self.chars[self.pos..self.pos + chars.len()] == chars[..]
        {
            self.pos += chars.len();
            true
        } else {
            false
        }
    }

    fn parse_or(&mut self) -> Result<i64, EvalError> {
        let mut left = self.parse_xor()?;
        while let Some('|') = self.peek() {
            self.pos += 1;
            let right = self.parse_xor()?;
            left |= right;
        }
        Ok(left)
    }

    fn parse_xor(&mut self) -> Result<i64, EvalError> {
        let mut left = self.parse_and()?;
        while let Some('^') = self.peek() {
            self.pos += 1;
            let right = self.parse_and()?;
            left ^= right;
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<i64, EvalError> {
        let mut left = self.parse_shift()?;
        while let Some('&') = self.peek() {
            self.pos += 1;
            let right = self.parse_shift()?;
            left &= right;
        }
        Ok(left)
    }

    fn parse_shift(&mut self) -> Result<i64, EvalError> {
        let mut left = self.parse_add()?;
        loop {
            if self.consume_str("<<") {
                let right = self.parse_add()?;
                if !(0..64).contains(&right) {
                    return Err(EvalError::DomainError);
                }
                left = left.wrapping_shl(right as u32);
            } else if self.consume_str(">>") {
                let right = self.parse_add()?;
                if !(0..64).contains(&right) {
                    return Err(EvalError::DomainError);
                }
                left = left.wrapping_shr(right as u32);
            } else {
                break;
            }
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> Result<i64, EvalError> {
        let mut left = self.parse_mul()?;
        loop {
            match self.peek() {
                Some('+') => {
                    self.pos += 1;
                    let right = self.parse_mul()?;
                    left = left.wrapping_add(right);
                }
                Some('-') => {
                    self.pos += 1;
                    let right = self.parse_mul()?;
                    left = left.wrapping_sub(right);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<i64, EvalError> {
        let mut left = self.parse_unary()?;
        loop {
            match self.peek() {
                Some('*') => {
                    self.pos += 1;
                    let right = self.parse_unary()?;
                    left = left.wrapping_mul(right);
                }
                Some('/') => {
                    self.pos += 1;
                    let right = self.parse_unary()?;
                    if right == 0 {
                        return Err(EvalError::DivisionByZero);
                    }
                    left = left.wrapping_div(right);
                }
                Some('%') => {
                    self.pos += 1;
                    let right = self.parse_unary()?;
                    if right == 0 {
                        return Err(EvalError::DivisionByZero);
                    }
                    left = left.wrapping_rem(right);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<i64, EvalError> {
        match self.peek() {
            Some('~') => {
                self.pos += 1;
                Ok(!self.parse_unary()?)
            }
            Some('-') => {
                self.pos += 1;
                Ok(self.parse_unary()?.wrapping_neg())
            }
            Some('+') => {
                self.pos += 1;
                self.parse_unary()
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<i64, EvalError> {
        self.skip_ws();
        match self.peek() {
            Some('(') => {
                self.pos += 1;
                let v = self.parse_or()?;
                if self.peek() != Some(')') {
                    return Err(EvalError::MissingParen);
                }
                self.pos += 1;
                Ok(v)
            }
            Some(c) => {
                let start = self.pos;
                while self.pos < self.chars.len() {
                    let ch = self.chars[self.pos];
                    if ch.is_ascii_alphanumeric() {
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                if start == self.pos {
                    return Err(EvalError::UnexpectedCharacter(c));
                }
                let text: String = self.chars[start..self.pos].iter().collect();
                parse_radix(&text, self.base).ok_or_else(|| EvalError::UnexpectedToken(text))
            }
            None => Err(EvalError::UnexpectedEnd),
        }
    }
}

// ---------------------------------------------------------------------------
// IPv4 subnet / CIDR
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct SubnetInfo {
    pub input: String,
    pub cidr: u8,
    pub network: String,
    pub broadcast: String,
    pub netmask: String,
    pub wildcard: String,
    pub first_host: String,
    pub last_host: String,
    pub usable_hosts: u64,
    pub total_addresses: u64,
}

pub fn parse_ipv4(s: &str) -> Option<u32> {
    let parts: Vec<&str> = s.trim().split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    let mut value = 0u32;
    for part in parts {
        if part.is_empty() || part.len() > 3 || !part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let octet: u32 = part.parse().ok()?;
        if octet > 255 {
            return None;
        }
        value = (value << 8) | octet;
    }
    Some(value)
}

pub fn ipv4_to_string(ip: u32) -> String {
    format!(
        "{}.{}.{}.{}",
        (ip >> 24) & 255,
        (ip >> 16) & 255,
        (ip >> 8) & 255,
        ip & 255
    )
}

pub fn subnet_info(input: &str) -> Result<SubnetInfo, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Enter an IPv4 address or CIDR".to_string());
    }
    let (ip_str, prefix) = match trimmed.split_once('/') {
        Some((ip, p)) => {
            let prefix: u8 = p
                .trim()
                .parse()
                .map_err(|_| "Invalid prefix length".to_string())?;
            if prefix > 32 {
                return Err("Prefix must be between 0 and 32".to_string());
            }
            (ip.trim(), prefix)
        }
        None => (trimmed, 32),
    };
    let ip = parse_ipv4(ip_str).ok_or_else(|| "Invalid IPv4 address".to_string())?;
    let mask: u32 = if prefix == 0 {
        0
    } else {
        u32::MAX << (32 - prefix)
    };
    let network = ip & mask;
    let broadcast = network | !mask;
    let total = 1u64 << (32 - prefix);
    let (usable, first, last) = if prefix >= 31 {
        (total, network, broadcast)
    } else {
        (total - 2, network + 1, broadcast - 1)
    };
    Ok(SubnetInfo {
        input: trimmed.to_string(),
        cidr: prefix,
        network: ipv4_to_string(network),
        broadcast: ipv4_to_string(broadcast),
        netmask: ipv4_to_string(mask),
        wildcard: ipv4_to_string(!mask),
        first_host: ipv4_to_string(first),
        last_host: ipv4_to_string(last),
        usable_hosts: usable,
        total_addresses: total,
    })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: f64, b: f64) {
        assert!((a - b).abs() <= 1e-6 * b.abs().max(1.0), "{a} != {b}");
    }

    #[test]
    fn formats_numbers_in_both_groupings() {
        assert_eq!(format_number(15011.0, false), "15,011");
        assert_eq!(format_number(15011.0, true), "15,011");
        assert_eq!(format_number(125450.75, true), "1,25,450.75");
        assert_eq!(format_number(125450.75, false), "125,450.75");
        assert_eq!(format_number(2422.5, true), "2,422.5");
        assert_eq!(format_number(0.0, true), "0");
        assert_eq!(format_number(-0.0000001, true), "0");
        assert_eq!(format_fixed(21130.0, 2, false), "21,130.00");
        assert_eq!(format_fixed(8513.0, 2, true), "8,513.00");
        assert_eq!(parse_number("1,25,450.75"), Some(125450.75));
        assert_eq!(parse_number("abc"), None);
    }

    #[test]
    fn evaluates_precedence_and_functions() {
        assert_close(evaluate("12,450 × 1.18 + 320").unwrap(), 15011.0);
        assert_close(evaluate("2 + 3 * 4").unwrap(), 14.0);
        assert_close(evaluate("(2 + 3) * 4").unwrap(), 20.0);
        assert_close(evaluate("2 ^ 3 ^ 2").unwrap(), 512.0);
        assert_close(evaluate("-7%").unwrap(), -0.07);
        assert_close(evaluate("5!").unwrap(), 120.0);
        assert_close(evaluate("sin(0) + cos(0)").unwrap(), 1.0);
        assert_close(evaluate("log(1000) + ln(e)").unwrap(), 4.0);
        assert_close(evaluate("sqrt(81) + cbrt(27)").unwrap(), 12.0);
        assert!(evaluate("2π").is_err()); // implicit multiplication is rejected
    }

    #[test]
    fn rejects_bad_expressions() {
        assert_eq!(evaluate(""), Err(EvalError::Empty));
        assert_eq!(evaluate("1/0"), Err(EvalError::DivisionByZero));
        assert_eq!(evaluate("sqrt(-4)"), Err(EvalError::DomainError));
        assert_eq!(evaluate("ln(0)"), Err(EvalError::DomainError));
        assert_eq!(evaluate("(2+3"), Err(EvalError::MissingParen));
        assert!(matches!(
            evaluate("2 & 3"),
            Err(EvalError::UnexpectedCharacter('&'))
        ));
        assert!(evaluate("foo(2)").is_err());
    }

    #[test]
    fn calculator_percent_semantics() {
        assert_close(evaluate("2,850 - 15%").unwrap(), 2422.5);
        assert_close(evaluate("100 + 10%").unwrap(), 110.0);
        assert_close(evaluate("100 + 10% + 10%").unwrap(), 121.0);
        assert_close(evaluate("200 * 15%").unwrap(), 30.0);
        assert_close(evaluate("15%").unwrap(), 0.15);
    }

    #[test]
    fn step_solver_matches_reference_expression() {
        let (steps, result) = solve_steps("12,450 × 1.18 + 320 ÷ 4", false).unwrap();
        assert_close(result, 14771.0);
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0].detail, "12,450 × 1.18 = 14,691");
        assert_eq!(steps[1].detail, "320 ÷ 4 = 80");
        assert_eq!(steps[2].detail, "14,691 + 80 = 14,771");
        assert_eq!(steps[2].title, "Add remaining terms");
    }

    #[test]
    fn converts_length_mass_area_time_data_volume_speed() {
        assert_close(
            convert_units(1250.0, &LENGTH_UNITS[0], &LENGTH_UNITS[5]),
            4101.0498687664,
        );
        assert_close(
            convert_units(1.0, &LENGTH_UNITS[5], &LENGTH_UNITS[0]),
            0.3048,
        );
        assert_close(
            convert_units(1.0, &MASS_UNITS[0], &MASS_UNITS[4]),
            2.2046226218,
        );
        assert_close(convert_units(1.0, &AREA_UNITS[4], &AREA_UNITS[2]), 43560.0);
        assert_close(convert_units(1.0, &TIME_UNITS[3], &TIME_UNITS[2]), 60.0);
        assert_close(convert_units(1.0, &DATA_UNITS[3], &DATA_UNITS[2]), 1000.0);
        assert_close(convert_units(1.0, &DATA_UNITS[7], &DATA_UNITS[6]), 1024.0);
        assert_close(
            convert_units(1.0, &VOLUME_UNITS[9], &VOLUME_UNITS[0]),
            3.785411784,
        );
        assert_close(convert_units(36.0, &SPEED_UNITS[1], &SPEED_UNITS[0]), 10.0);
        assert_close(
            convert_units(1.0, &SPEED_UNITS[3], &SPEED_UNITS[2]),
            1.1507794480,
        );
    }

    #[test]
    fn converts_temperatures() {
        assert_close(convert_temperature(0.0, 0, 1), 32.0);
        assert_close(convert_temperature(100.0, 0, 1), 212.0);
        assert_close(convert_temperature(-40.0, 0, 1), -40.0);
        assert_close(convert_temperature(0.0, 0, 2), 273.15);
        assert_close(convert_temperature(32.0, 1, 0), 0.0);
        assert_close(convert_temperature(273.15, 2, 0), 0.0);
    }

    #[test]
    fn currency_defaults_and_editable_overrides() {
        let list = default_currencies();
        assert_eq!(list[0].code, "BDT");
        assert_close(list[0].bdt_per_unit, 1.0);
        assert_close(
            convert_currency(250.0, DEFAULT_USD_BDT, 84.52).unwrap(),
            250.0 * DEFAULT_USD_BDT / 84.52,
        );
        let mut overrides = BTreeMap::new();
        overrides.insert("USD".to_string(), 100.0);
        let custom = currencies_with_overrides(&overrides);
        assert_close(custom[1].bdt_per_unit, 100.0);
        assert_close(convert_currency(10.0, 100.0, 1.0).unwrap(), 1000.0);
        assert_eq!(convert_currency(10.0, 0.0, 1.0), None);
    }

    #[test]
    fn bmi_and_categories() {
        assert_close(bmi(72.0, 175.0).unwrap(), 23.5102040816);
        assert_eq!(bmi_category(18.49), "Underweight");
        assert_eq!(bmi_category(18.5), "Normal");
        assert_eq!(bmi_category(25.0), "Overweight");
        assert_eq!(bmi_category(30.0), "Obese");
        assert_eq!(bmi(72.0, 0.0), None);
    }

    #[test]
    fn land_editable_units() {
        let cfg = LandConfig::default();
        assert_close(land_convert(1.0, 2, 3, cfg), 14400.0);
        assert_close(land_convert(1.0, 1, 3, cfg), 720.0);
        assert_close(land_convert(1.0, 0, 1, cfg), 0.605);
        assert_close(land_convert(1.0, 3, 2, cfg), 1.0 / 14400.0);
        let custom = LandConfig {
            katha_sqft: 1000.0,
            ..cfg
        };
        assert_close(land_convert(1.0, 1, 3, custom), 1000.0);
        let custom2 = LandConfig {
            bigha_katha: 10.0,
            ..cfg
        };
        assert_close(land_convert(1.0, 2, 3, custom2), 7200.0);
    }

    #[test]
    fn emi_formula_and_zero_interest() {
        let res = emi(1_000_000.0, 10.0, 60).unwrap();
        assert_close(res.monthly, 21247.04104586);
        assert!(res.total_interest > 0.0);
        assert_close(res.total_payment, res.monthly * 60.0);
        let zero = emi(120_000.0, 0.0, 12).unwrap();
        assert_close(zero.monthly, 10_000.0);
        assert_close(zero.total_interest, 0.0);
        assert_eq!(emi(1000.0, 5.0, 0), None);
        assert_eq!(emi(-1.0, 5.0, 12), None);
    }

    #[test]
    fn discount_and_bill_split() {
        let (final_price, saved) = discount(2499.0, 25.0).unwrap();
        assert_close(final_price, 1874.25);
        assert_close(saved, 624.75);
        assert_eq!(discount(100.0, 101.0), None);
        let bill = bill_split(148.0, 4, 15.0).unwrap();
        assert_close(bill.tip, 22.2);
        assert_close(bill.total, 170.2);
        assert_close(bill.per_person, 42.55);
        assert_eq!(bill_split(100.0, 0, 10.0), None);
    }

    #[test]
    fn ugc_gpa_and_cgpa() {
        assert_close(grade_point("A+").unwrap(), 4.0);
        assert_close(grade_point("A-").unwrap(), 3.5);
        assert_eq!(grade_point("Z"), None);
        let courses = vec![
            Course::new("Calculus II", 4.0, "A"),
            Course::new("Data Structures", 4.0, "A-"),
            Course::new("Physics Lab", 3.0, "B+"),
            Course::new("Linear Algebra", 4.0, "A"),
        ];
        // (4×3.75 + 4×3.50 + 3×3.25 + 4×3.75) / 15 = 53.75 / 15
        assert_close(gpa(&courses).unwrap(), 53.75 / 15.0);
        assert_close(gpa(&courses).unwrap(), 3.5833333333);
        assert_eq!(gpa(&[]), None);
        let sems = vec![
            SavedSemester {
                name: "Semester 1".into(),
                credits: 15.0,
                gpa: 3.75,
                courses: vec![],
            },
            SavedSemester {
                name: "Semester 2".into(),
                credits: 18.0,
                gpa: 3.5,
                courses: vec![],
            },
        ];
        assert_close(cgpa(&sems).unwrap(), (15.0 * 3.75 + 18.0 * 3.5) / 33.0);
        assert_eq!(cgpa(&[]), None);
    }

    #[test]
    fn cash_counter_totals() {
        let counts = [4, 6, 3, 5, 4, 5, 8, 4, 5, 3];
        let (notes, total) = cash_totals(&counts);
        assert_eq!(notes, 47);
        assert_eq!(total, 8513);
        assert_eq!(cash_totals(&[0; 10]), (0, 0));
        assert_eq!(DENOMINATIONS[0], 1000);
        assert_eq!(DENOMINATIONS[9], 1);
    }

    #[test]
    fn zakat_eligibility_and_due() {
        let res = zakat(
            240_000.0, 180_000.0, 45_000.0, 320_000.0, 60_000.0, 85_000.0,
        );
        assert_close(res.net_assets, 725_000.0);
        assert!(res.eligible);
        assert_close(res.due, 18_125.0);
        let below = zakat(10_000.0, 0.0, 0.0, 0.0, 5_000.0, 85_000.0);
        assert_close(below.net_assets, 5_000.0);
        assert!(!below.eligible);
        assert_close(below.due, 0.0);
        let negative = zakat(10.0, 0.0, 0.0, 0.0, 999.0, 85_000.0);
        assert_close(negative.net_assets, 0.0);
        let boundary = zakat(85_000.0, 0.0, 0.0, 0.0, 0.0, 85_000.0);
        assert!(boundary.eligible);
        assert_close(boundary.due, 2125.0);
    }

    #[test]
    fn amount_in_words_both_systems() {
        assert_eq!(
            amount_in_words(125_450.75, true),
            "One Lakh Twenty-Five Thousand Four Hundred Fifty Taka and Seventy-Five Paisa"
        );
        assert_eq!(
            amount_in_words(125_450.75, false),
            "One Hundred Twenty-Five Thousand Four Hundred Fifty Taka and Seventy-Five Paisa"
        );
        assert_eq!(amount_in_words(1_000_000.0, true), "Ten Lakh Taka Only");
        assert_eq!(amount_in_words(1_000_000.0, false), "One Million Taka Only");
        assert_eq!(amount_in_words(0.0, true), "Zero Taka Only");
        assert_eq!(
            amount_in_words(-5.5, true),
            "Minus Five Taka and Fifty Paisa"
        );
        assert_eq!(amount_in_words(f64::NAN, true), "Invalid amount");
    }

    #[test]
    fn password_entropy_and_strength() {
        assert_eq!(charset_size("abc"), 26);
        assert_eq!(charset_size("Ab1!"), 26 + 26 + 10 + 33);
        assert_eq!(password_entropy_bits(""), 0.0);
        assert_close(password_entropy_bits("abc"), 3.0 * 26f64.log2());
        assert_eq!(password_strength(10.0).0, "Very weak");
        assert_eq!(password_strength(45.0).0, "Fair");
        assert_eq!(password_strength(91.7), ("Strong", 3));
        assert_eq!(password_strength(130.0), ("Very strong", 4));
        assert_eq!(crack_time_label(0.0, 1e10), "—");
        assert_eq!(crack_time_label(40.0, 0.0), "—");
        assert_eq!(crack_time_label(2.0, 10.0), "< 1 second");
        assert!(crack_time_label(91.7, 1e10).ends_with(" yrs"));
        assert!(
            crack_time_label(40.0, 1.0).contains("sec")
                || crack_time_label(40.0, 1.0).contains("yrs")
        );
    }

    #[test]
    fn hash_and_base64_vectors() {
        assert_eq!(base64_encode("rustly-calc-v2"), "cnVzdGx5LWNhbGMtdjI=");
        assert_eq!(
            base64_decode("cnVzdGx5LWNhbGMtdjI=").unwrap(),
            "rustly-calc-v2"
        );
        assert!(base64_decode("!!!not-base64!!!").is_err());
        assert_eq!(
            sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(md5_hex("abc"), "900150983cd24fb0d6963f7d28e17f72");
    }

    #[test]
    fn programmer_bases_and_bitwise() {
        assert_eq!(format_radix(255, 16), "FF");
        assert_eq!(format_radix(255, 8), "377");
        assert_eq!(format_radix(255, 2), "11111111");
        assert_eq!(format_radix_grouped(255, 2), "1111 1111");
        assert_eq!(parse_radix("FF", 16), Some(255));
        assert_eq!(parse_radix("1010", 2), Some(10));
        assert_eq!(parse_radix("2", 2), None);
        assert_eq!(eval_programmer("FF", 16).unwrap(), 255);
        assert_eq!(eval_programmer("A + 5", 16).unwrap(), 15);
        assert_eq!(eval_programmer("FF & 0F", 16).unwrap(), 15);
        assert_eq!(eval_programmer("1 << 4", 10).unwrap(), 16);
        assert_eq!(eval_programmer("10 / 3", 10).unwrap(), 3);
        assert_eq!(
            eval_programmer("10 / 0", 10),
            Err(EvalError::DivisionByZero)
        );
    }

    #[test]
    fn subnet_calculations() {
        let info = subnet_info("192.168.1.42/24").unwrap();
        assert_eq!(info.network, "192.168.1.0");
        assert_eq!(info.broadcast, "192.168.1.255");
        assert_eq!(info.netmask, "255.255.255.0");
        assert_eq!(info.wildcard, "0.0.0.255");
        assert_eq!(info.first_host, "192.168.1.1");
        assert_eq!(info.last_host, "192.168.1.254");
        assert_eq!(info.usable_hosts, 254);
        assert_eq!(info.total_addresses, 256);
        let slash30 = subnet_info("10.0.0.5/30").unwrap();
        assert_eq!(slash30.network, "10.0.0.4");
        assert_eq!(slash30.broadcast, "10.0.0.7");
        assert_eq!(slash30.usable_hosts, 2);
        let slash0 = subnet_info("1.2.3.4/0").unwrap();
        assert_eq!(slash0.network, "0.0.0.0");
        assert_eq!(slash0.broadcast, "255.255.255.255");
        assert_eq!(slash0.usable_hosts, 4_294_967_294);
        assert_eq!(subnet_info("192.168.1.1/32").unwrap().usable_hosts, 1);
        assert_eq!(subnet_info("192.168.1.1/31").unwrap().usable_hosts, 2);
        assert!(subnet_info("999.1.1.1/24").is_err());
        assert!(subnet_info("192.168.1.1/33").is_err());
        assert!(subnet_info("").is_err());
    }

    #[test]
    fn push_digit_guards_runaway_input() {
        let mut s = String::new();
        for c in "123456789012345".chars() {
            push_digit(&mut s, c);
        }
        assert_eq!(s, "123456789012");
        let mut d = String::from("12");
        push_digit(&mut d, '.');
        push_digit(&mut d, '.');
        push_digit(&mut d, '5');
        assert_eq!(d, "12.5");
        pop_digit(&mut d);
        assert_eq!(d, "12.");
    }
}
