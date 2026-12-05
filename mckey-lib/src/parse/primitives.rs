//! Primitive and small built-in [`Parse`] impls.
//!
//! Leaves **do not** skip leading whitespace. Spacing in a template is exact.

use super::cursor::{Cursor, preview};
use super::error::ParseError;
use super::traits::Parse;

fn is_ascii_digit(b: u8) -> bool {
    b.is_ascii_digit()
}

fn parse_signed_integral<T: std::str::FromStr>(
    c: &mut Cursor<'_>,
    label: &str,
) -> Result<T, ParseError> {
    if c.is_empty() {
        return Err(c.error(format!("expected {label}")));
    }
    let r = c.rest();
    let bytes = r.as_bytes();
    let mut end = 0usize;
    if bytes[0] == b'+' || bytes[0] == b'-' {
        end = 1;
    }
    let start_digits = end;
    while end < bytes.len() && is_ascii_digit(bytes[end]) {
        end += 1;
    }
    if end == start_digits {
        return Err(c.error(format!(
            "expected {label}, got {}",
            preview(&r.chars().take(8).collect::<String>(), 8)
        )));
    }
    let token = &r[..end];
    match token.parse::<T>() {
        Ok(v) => {
            c.advance(end);
            Ok(v)
        }
        Err(_) => {
            let err = c.error(format!("invalid {label}: {token}")).as_committed();
            c.advance(end);
            Err(err)
        }
    }
}

/// Sign, digits, optional fraction, optional exponent. Stops before the next delimiter.
fn parse_double_token(c: &mut Cursor<'_>) -> Result<f64, ParseError> {
    if c.is_empty() {
        return Err(c.error("expected Double"));
    }
    let r = c.rest();
    let bytes = r.as_bytes();
    let mut end = 0usize;
    if bytes[0] == b'+' || bytes[0] == b'-' {
        end = 1;
    }
    let start_mantissa = end;
    while end < bytes.len() && is_ascii_digit(bytes[end]) {
        end += 1;
    }
    if end < bytes.len() && bytes[end] == b'.' {
        end += 1;
        while end < bytes.len() && is_ascii_digit(bytes[end]) {
            end += 1;
        }
    }
    if end == start_mantissa || (end == start_mantissa + 1 && bytes[start_mantissa] == b'.') {
        return Err(c.error(format!(
            "expected Double, got {}",
            preview(&r.chars().take(8).collect::<String>(), 8)
        )));
    }
    if end < bytes.len() && (bytes[end] == b'e' || bytes[end] == b'E') {
        let exp_mark = end;
        end += 1;
        if end < bytes.len() && (bytes[end] == b'+' || bytes[end] == b'-') {
            end += 1;
        }
        let exp_digits = end;
        while end < bytes.len() && is_ascii_digit(bytes[end]) {
            end += 1;
        }
        if end == exp_digits {
            end = exp_mark;
        }
    }
    let token = &r[..end];
    match token.parse::<f64>() {
        Ok(v) => {
            c.advance(end);
            Ok(v)
        }
        Err(_) => {
            let err = c.error(format!("invalid Double: {token}")).as_committed();
            c.advance(end);
            Err(err)
        }
    }
}

macro_rules! impl_int {
    ($($t:ty),* $(,)?) => {$(
        impl Parse for $t {
            fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
                parse_signed_integral(c, stringify!($t))
            }
        }
    )*};
}

impl_int!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

/// Optional horizontal space (template `~` / `Unit`).
impl Parse for () {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        c.skip_hspace();
        Ok(())
    }
}

impl Parse for char {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        let mut chars = c.rest().chars();
        let ch = chars.next().ok_or_else(|| c.error("expected char"))?;
        c.advance(ch.len_utf8());
        Ok(ch)
    }
}

impl Parse for bool {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        let mark = c.absolute_pos();
        match c.take_word_here() {
            Err(e) => Err(e),
            Ok(token) => match token.to_ascii_lowercase().as_str() {
                "true" => Ok(true),
                "false" => Ok(false),
                _ => Err(c
                    .error_at(mark, format!("expected bool, got {}", preview(token, 16)))
                    .as_committed()),
            },
        }
    }
}

impl Parse for f64 {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        parse_double_token(c)
    }
}

impl Parse for f32 {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        parse_double_token(c).map(|v| v as f32)
    }
}

/// Non-whitespace token (`\S+`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Word(pub String);

impl Word {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::ops::Deref for Word {
    type Target = str;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<Word> for String {
    fn from(w: Word) -> Self {
        w.0
    }
}

impl Parse for Word {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        Ok(Word(c.take_word_here()?.to_string()))
    }
}

/// One physical line, including interior spaces. The terminator is consumed, not kept.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Line(pub String);

impl Line {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::ops::Deref for Line {
    type Target = str;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<Line> for String {
    fn from(l: Line) -> Self {
        l.0
    }
}

impl Parse for Line {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        Ok(Line(c.take_line()?.to_string()))
    }
}

/// Entire remaining fragment (does not trim).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Rest(pub String);

impl Rest {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::ops::Deref for Rest {
    type Target = str;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<Rest> for String {
    fn from(r: Rest) -> Self {
        r.0
    }
}

impl Parse for Rest {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        Ok(Rest(c.take_rest().to_string()))
    }
}

/// One cardinal character: `N/U/^`, `S/D/v`, `E/R/>`, `W/L/<`. Consumes only that character.
impl Parse for crate::geometry::Dir {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        let ch = c
            .rest()
            .chars()
            .next()
            .ok_or_else(|| c.error("expected direction"))?;
        match crate::geometry::Dir::from_char(ch) {
            Some(d) => {
                c.advance(ch.len_utf8());
                Ok(d)
            }
            None => Err(c.error(format!("expected direction, got '{ch}'"))),
        }
    }
}

/// `"3,4"`, `"3 4"`, `"3;4"`, `"(3,4)"` — optional hspace around the separator.
impl Parse for crate::geometry::Pos {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        let paren = c.starts_with("(");
        if paren {
            c.advance(1);
            c.skip_hspace();
        }
        let x = i32::parse_from(c)?;
        c.skip_hspace();
        if c.starts_with(",") || c.starts_with(";") {
            c.advance(1);
            c.skip_hspace();
        }
        let y = i32::parse_from(c)?;
        if paren {
            c.skip_hspace();
            c.expect_literal(")")?;
        }
        Ok(crate::geometry::Pos::new(x, y))
    }
}

impl<T0: Parse> Parse for (T0,) {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        Ok((T0::parse_from(c)?,))
    }
}

impl<T0: Parse, T1: Parse> Parse for (T0, T1) {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        let a = T0::parse_from(c)?;
        c.expect_hspace()?;
        let b = T1::parse_from(c)?;
        Ok((a, b))
    }
}

impl<T0: Parse, T1: Parse, T2: Parse> Parse for (T0, T1, T2) {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        let a = T0::parse_from(c)?;
        c.expect_hspace()?;
        let b = T1::parse_from(c)?;
        c.expect_hspace()?;
        let d = T2::parse_from(c)?;
        Ok((a, b, d))
    }
}

impl<T0: Parse, T1: Parse, T2: Parse, T3: Parse> Parse for (T0, T1, T2, T3) {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        let a = T0::parse_from(c)?;
        c.expect_hspace()?;
        let b = T1::parse_from(c)?;
        c.expect_hspace()?;
        let d = T2::parse_from(c)?;
        c.expect_hspace()?;
        let e = T3::parse_from(c)?;
        Ok((a, b, d, e))
    }
}
