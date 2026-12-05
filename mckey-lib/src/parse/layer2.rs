//! Layer 3 — first-class [`Parser`] and ZST combinators for derive.
//!
//! Layer 2 (`#[derive(Parse)]` + `#[format]`) expands into the ZST combinators
//! (zero alloc per parse). Hand-written day code uses [`Parser`].

use std::collections::HashSet;
use std::hash::Hash;
use std::marker::PhantomData;
use std::sync::Arc;

use regex::Regex;

use super::collections::{glued_run, split_and_collect};
use super::cursor::{Cursor, normalize_newlines, preview};
use super::error::ParseError;
use super::sep::{SepSpec, parse_spec, split_ranges, strip_trailing_lfs_end};
use super::traits::{Parse, parse_window};
use super::{Lines, Sep};

// ---------------------------------------------------------------------------
// Parser<T> — type-erased first-class parser (hand-written Layer 3)
// ---------------------------------------------------------------------------

/// First-class parser producing `T`.
///
/// ```
/// use mckey_lib::parse::layer2::Parser;
///
/// let v = Parser::<i32>::of().sep_by(",").parse("1,2,3").unwrap();
/// assert_eq!(v, vec![1, 2, 3]);
/// ```
#[derive(Clone)]
pub struct Parser<T> {
    f: Arc<dyn Fn(&mut Cursor<'_>) -> Result<T, ParseError> + Send + Sync>,
}

impl<T: 'static> Parser<T> {
    pub fn from_fn(
        f: impl Fn(&mut Cursor<'_>) -> Result<T, ParseError> + Send + Sync + 'static,
    ) -> Self {
        Self { f: Arc::new(f) }
    }

    pub fn run(&self, c: &mut Cursor<'_>) -> Result<T, ParseError> {
        (self.f)(c)
    }

    /// Parse a complete fragment (trailing newlines allowed). CRLF is normalized.
    pub fn parse(&self, input: &str) -> Result<T, ParseError> {
        self.parse_with(input, |c| c.expect_end())
    }

    /// Parse a complete fragment. Nothing may remain, including a trailing newline.
    pub fn parse_exact(&self, input: &str) -> Result<T, ParseError> {
        self.parse_with(input, |c| c.expect_end_exact())
    }

    fn parse_with(
        &self,
        input: &str,
        end: impl FnOnce(&mut Cursor<'_>) -> Result<(), ParseError>,
    ) -> Result<T, ParseError> {
        if input.as_bytes().contains(&b'\r') {
            let owned = normalize_newlines(input);
            let mut c = Cursor::from_normalized(&owned);
            let v = self.run(&mut c)?;
            end(&mut c)?;
            Ok(v)
        } else {
            let mut c = Cursor::from_normalized(input);
            let v = self.run(&mut c)?;
            end(&mut c)?;
            Ok(v)
        }
    }

    pub fn map<U: 'static>(self, g: impl Fn(T) -> U + Send + Sync + 'static) -> Parser<U> {
        Parser::from_fn(move |c| self.run(c).map(&g))
    }

    pub fn emap<U: 'static>(
        self,
        g: impl Fn(T) -> Result<U, ParseError> + Send + Sync + 'static,
    ) -> Parser<U> {
        Parser::from_fn(move |c| {
            let mark = c.absolute_pos();
            let v = self.run(c)?;
            g(v).map_err(|e| e.positioned_if_detached(c.origin(), mark))
        })
    }

    /// Convert a successful value. Failure is attached to the start of this token.
    pub fn validate<U: 'static>(
        self,
        g: impl Fn(T) -> Result<U, String> + Send + Sync + 'static,
    ) -> Parser<U> {
        Parser::from_fn(move |c| {
            let mark = c.absolute_pos();
            let v = self.run(c)?;
            g(v).map_err(|msg| c.error_at(mark, msg))
        })
    }

    pub fn flat_map<U: 'static>(
        self,
        g: impl Fn(T) -> Parser<U> + Send + Sync + 'static,
    ) -> Parser<U> {
        Parser::from_fn(move |c| {
            let a = self.run(c)?;
            g(a).run(c)
        })
    }

    pub fn zip<U: 'static>(self, other: Parser<U>) -> Parser<(T, U)> {
        Parser::from_fn(move |c| {
            let a = self.run(c)?;
            let b = other.run(c)?;
            Ok((a, b))
        })
    }

    /// Run `other` after this parser and keep `other`'s value.
    pub fn then_keep<U: 'static>(self, other: Parser<U>) -> Parser<U> {
        Parser::from_fn(move |c| {
            self.run(c)?;
            other.run(c)
        })
    }

    /// Run `other` after this parser and keep this parser's value.
    pub fn keep_then<U: 'static>(self, other: Parser<U>) -> Parser<T> {
        Parser::from_fn(move |c| {
            let a = self.run(c)?;
            other.run(c)?;
            Ok(a)
        })
    }

    pub fn between<O: 'static, C: 'static>(self, open: Parser<O>, close: Parser<C>) -> Parser<T> {
        Parser::from_fn(move |c| {
            open.run(c)?;
            let v = self.run(c)?;
            close.run(c)?;
            Ok(v)
        })
    }

    /// Prefer `self`; if it is an empty failure, try `other`.
    pub fn or(self, other: Self) -> Self {
        Parser::from_fn(move |c| {
            let mark = c.absolute_pos();
            match self.run(c) {
                Ok(v) => Ok(v),
                Err(e1) if !e1.is_empty_failure(c.absolute_pos(), mark) => Err(e1),
                Err(e1) => match other.run(c) {
                    Ok(v) => Ok(v),
                    Err(e2) => Err(ParseError::merge(e1, e2)),
                },
            }
        })
    }

    pub fn sep_by(self, spec: &'static str) -> Parser<Vec<T>> {
        self.sep_by_drop(spec, None)
    }

    pub fn sep_by_drop(self, spec: &'static str, drop_empty: Option<bool>) -> Parser<Vec<T>> {
        Parser::from_fn(move |c| {
            let mut sep = parse_spec(spec).map_err(|m| c.error(m))?;
            if let SepSpec::Exact { value, .. } = &sep
                && value.is_empty()
            {
                return Err(c.error("empty separator (use :glued)"));
            }
            if let Some(drop) = drop_empty {
                sep = sep.with_drop_empty(drop);
            }
            collect_parser_sep(&self, c, &sep, |i| format!("[{i}]"))
        })
    }

    /// Typed separator, same as [`sep_by`](Self::sep_by) with a parsed spec.
    pub fn sep_by_sep(self, sep: SepSpec) -> Parser<Vec<T>> {
        Parser::from_fn(move |c| {
            if let SepSpec::Exact { value, .. } = &sep
                && value.is_empty()
            {
                return Err(c.error("empty separator (use :glued)"));
            }
            collect_parser_sep(&self, c, &sep, |i| format!("[{i}]"))
        })
    }

    pub fn sep_by1(self, spec: &'static str) -> Parser<Vec<T>> {
        nonempty_at_mark(self.sep_by(spec), "expected at least one element")
    }

    pub fn many(self) -> Parser<Vec<T>> {
        Parser::from_fn(move |c| {
            let mut out = Vec::new();
            while !c.is_empty() {
                let mark = c.absolute_pos();
                match self.run(c) {
                    Ok(_) if c.absolute_pos() == mark => break,
                    Ok(v) => out.push(v),
                    Err(e) if e.is_empty_failure(c.absolute_pos(), mark) => break,
                    Err(e) => return Err(e.as_committed()),
                }
            }
            Ok(out)
        })
    }

    pub fn many1(self) -> Parser<Vec<T>> {
        let inner = self.many();
        Parser::from_fn(move |c| {
            let xs = inner.run(c)?;
            if xs.is_empty() {
                Err(c.error("expected at least one element"))
            } else {
                Ok(xs)
            }
        })
    }

    pub fn opt(self) -> Parser<Option<T>> {
        Parser::from_fn(move |c| {
            let mark = c.absolute_pos();
            match self.run(c) {
                Ok(v) => Ok(Some(v)),
                Err(e) if e.is_empty_failure(c.absolute_pos(), mark) => Ok(None),
                Err(e) => Err(e),
            }
        })
    }

    /// On failure, restore the cursor and report an empty failure.
    pub fn attempt(self) -> Self {
        Parser::from_fn(move |c| {
            let mark = c.absolute_pos();
            match self.run(c) {
                Ok(v) => Ok(v),
                Err(e) => {
                    c.restore(mark);
                    Err(e.as_empty())
                }
            }
        })
    }

    /// On failure, report a committed failure (`|` / `.opt` will not retry).
    pub fn cut(self) -> Self {
        Parser::from_fn(move |c| self.run(c).map_err(|e| e.as_committed()))
    }

    /// Horizontal-whitespace separated list (`SepSpec::Hws`). Not [`super::Word`].
    pub fn words(self) -> Parser<Vec<T>> {
        self.sep_by_sep(SepSpec::Hws)
    }

    /// Comma-separated list with optional spaces/tabs around chunks (`:comma`).
    pub fn csv(self) -> Parser<Vec<T>> {
        self.sep_by("comma")
    }

    pub fn glued(self) -> Parser<Vec<T>> {
        Parser::from_fn(move |c| glued_run(c, |c| self.run(c)))
    }

    pub fn lines(self) -> Parser<Vec<T>> {
        Parser::from_fn(move |c| {
            collect_parser_sep(&self, c, &SepSpec::Newline { drop_empty: true }, |i| {
                format!("line[{i}]")
            })
        })
    }

    pub fn lines1(self) -> Parser<Vec<T>> {
        nonempty_at_mark(self.lines(), "expected at least one line")
    }

    pub fn blocks(self) -> Parser<Vec<T>> {
        Parser::from_fn(move |c| {
            collect_parser_sep(&self, c, &SepSpec::Blank { drop_empty: true }, |i| {
                format!("block[{i}]")
            })
        })
    }

    pub fn blocks1(self) -> Parser<Vec<T>> {
        nonempty_at_mark(self.blocks(), "expected at least one block")
    }

    pub fn pair(self, spec: &'static str) -> Parser<(T, T)> {
        Parser::from_fn(move |c| {
            let sep = parse_spec(spec).map_err(|m| c.error(m))?;
            let start = c.absolute_pos();
            let core_end = strip_trailing_lfs_end(c.origin(), start, c.limit());
            let ranges = split_ranges(c.origin(), start, core_end, &sep);
            if ranges.len() != 2 {
                return Err(c.error(format!(
                    "expected exactly 2 parts separated by {}, got {}",
                    preview(spec, 16),
                    ranges.len()
                )));
            }
            c.advance_to_end();
            let (a0, a1) = ranges[0];
            let (b0, b1) = ranges[1];
            let x = parse_window_parser(&self, c.origin(), a0, a1)?;
            let y = parse_window_parser(&self, c.origin(), b0, b1)?;
            Ok((x, y))
        })
    }
}

impl<T: Parse + 'static> Parser<T> {
    /// Type-driven parser (`T::parse_from`).
    pub fn of() -> Self {
        Parser::from_fn(T::parse_from)
    }
}

fn nonempty_at_mark<T: 'static>(inner: Parser<Vec<T>>, empty_msg: &'static str) -> Parser<Vec<T>> {
    Parser::from_fn(move |c| {
        let mark = c.absolute_pos();
        let xs = inner.run(c)?;
        if xs.is_empty() {
            c.restore(mark);
            Err(c.error(empty_msg))
        } else {
            Ok(xs)
        }
    })
}

fn parse_window_parser<T: 'static>(
    p: &Parser<T>,
    origin: &str,
    lo: usize,
    hi: usize,
) -> Result<T, ParseError> {
    let mut sub = Cursor::from_window(origin, lo, hi);
    let v = p.run(&mut sub)?;
    sub.expect_end_exact()?;
    Ok(v)
}

fn collect_parser_sep<T: 'static>(
    p: &Parser<T>,
    c: &mut Cursor<'_>,
    sep: &SepSpec,
    path: impl Fn(usize) -> String,
) -> Result<Vec<T>, ParseError> {
    match sep {
        SepSpec::Glued => glued_run(c, |c| p.run(c)),
        _ => {
            let start = c.absolute_pos();
            let core_end = strip_trailing_lfs_end(c.origin(), start, c.limit());
            let ranges = split_ranges(c.origin(), start, core_end, sep);
            let mut out = Vec::with_capacity(ranges.len());
            for (i, &(lo, hi)) in ranges.iter().enumerate() {
                match parse_window_parser(p, c.origin(), lo, hi) {
                    Ok(v) => out.push(v),
                    Err(e) => {
                        c.restore(start);
                        let e = e.in_field(&path(i));
                        let started = e.committed || ranges.iter().any(|&(a, b)| b > a);
                        return Err(if started { e.as_committed() } else { e });
                    }
                }
            }
            c.advance_to_end();
            Ok(out)
        }
    }
}

/// Escape hatch from a cursor function.
pub fn from<T: 'static>(
    f: impl Fn(&mut Cursor<'_>) -> Result<T, ParseError> + Send + Sync + 'static,
) -> Parser<T> {
    Parser::from_fn(f)
}

/// Escape hatch from a whole-fragment function.
pub fn whole<T: 'static>(
    f: impl Fn(&str) -> Result<T, ParseError> + Send + Sync + 'static,
) -> Parser<T> {
    Parser::from_fn(move |c| f(c.take_rest()))
}

/// Total fragment parser for valid puzzle input — no error branch.
pub fn total<T: 'static>(f: impl Fn(&str) -> T + Send + Sync + 'static) -> Parser<T> {
    whole(move |s| Ok(f(s)))
}

/// Compile `pattern` and extract every match as `T`.
pub fn extract_pat<T: Parse + 'static>(pattern: &str) -> Parser<Vec<T>> {
    let re = Regex::new(pattern).unwrap_or_else(|e| panic!("extract regex: {e}"));
    extract(&re)
}

/// Find every `regex` match in the remaining fragment and parse each match as `T`.
/// A zero-width match is an error — use a pattern that always consumes characters.
pub fn extract<T: Parse + 'static>(re: &Regex) -> Parser<Vec<T>> {
    let re = re.clone();
    Parser::from_fn(move |c| {
        let start = c.absolute_pos();
        let text = c.rest();
        let mut ranges = Vec::new();
        for m in re.find_iter(text) {
            if m.start() == m.end() {
                return Err(c.error_at(start + m.start(), "extract regex matched an empty string"));
            }
            ranges.push((start + m.start(), start + m.end()));
        }
        let mut out = Vec::new();
        for (i, &(lo, hi)) in ranges.iter().enumerate() {
            match parse_window::<T>(c.origin(), lo, hi) {
                Ok(v) => out.push(v),
                Err(e) => {
                    c.restore(start);
                    return Err(e.in_field(&format!("extract[{i}]")).as_committed());
                }
            }
        }
        c.advance_to_end();
        Ok(out)
    })
}

/// One token at the current position (`looking_at`). Does not search the remainder
/// — that is [`extract`]. Empty matches are rejected (empty failure).
pub fn regex(re: &Regex, expected: impl Into<String>) -> Parser<String> {
    let re = re.clone();
    let expected = expected.into();
    Parser::from_fn(move |c| {
        let hay = c.rest();
        match re.find(hay) {
            Some(m) if m.start() == 0 => {
                let n = m.end();
                if n == 0 {
                    Err(c.error(format!("regex for {expected} matched an empty string")))
                } else {
                    let token = m.as_str().to_string();
                    c.advance(n);
                    Ok(token)
                }
            }
            _ => Err(c.error(format!("expected {expected}"))),
        }
    })
}

/// Extract every signed integer from noisy text.
pub fn ints() -> Parser<Vec<i32>> {
    extract(&INT_RE)
}

/// Extract every signed long from noisy text.
pub fn longs() -> Parser<Vec<i64>> {
    extract(&INT_RE)
}

static INT_RE: std::sync::LazyLock<Regex> =
    std::sync::LazyLock::new(|| Regex::new(r"-?\d+").expect("int regex"));

// ---------------------------------------------------------------------------
// Combinator trait — ZST building blocks (derive / hot path)
// ---------------------------------------------------------------------------

/// A Layer-3 parser combinator producing [`Output`](Combinator::Output).
///
/// Method is [`run`](Combinator::run) (not `parse`) to avoid clashing with [`Parse::parse`].
pub trait Combinator {
    type Output;
    fn run(&self, c: &mut Cursor<'_>) -> Result<Self::Output, ParseError>;
}

#[derive(Debug, Clone, Copy)]
pub struct Lit {
    lit: &'static str,
}

impl Combinator for Lit {
    type Output = ();
    fn run(&self, c: &mut Cursor<'_>) -> Result<(), ParseError> {
        if self.lit.is_empty() {
            Ok(())
        } else {
            c.expect_literal(self.lit)
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Value<T> {
    _t: PhantomData<T>,
}

impl<T: Parse> Combinator for Value<T> {
    type Output = T;
    fn run(&self, c: &mut Cursor<'_>) -> Result<T, ParseError> {
        T::parse_from(c)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ValueUntil<T> {
    stop: &'static str,
    _t: PhantomData<T>,
}

impl<T: Parse> Combinator for ValueUntil<T> {
    type Output = T;
    fn run(&self, c: &mut Cursor<'_>) -> Result<T, ParseError> {
        let mut frag = c.take_until_window(self.stop)?;
        let parsed = (|| {
            let v = T::parse_from(&mut frag)?;
            frag.expect_end_exact()?;
            Ok(v)
        })();
        parsed.map_err(|e: ParseError| e.as_committed())
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SepUntil<C> {
    sep: &'static str,
    stop: &'static str,
    _c: PhantomData<C>,
}

impl<C: FromSep> Combinator for SepUntil<C> {
    type Output = C;
    fn run(&self, c: &mut Cursor<'_>) -> Result<C, ParseError> {
        let mut frag = c.take_until_window(self.stop)?;
        C::from_sep(&mut frag, self.sep).map_err(|e| e.as_committed())
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SepRest<C> {
    sep: &'static str,
    _c: PhantomData<C>,
}

impl<C: FromSep> Combinator for SepRest<C> {
    type Output = C;
    fn run(&self, c: &mut Cursor<'_>) -> Result<C, ParseError> {
        C::from_sep(c, self.sep)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Field<C> {
    name: &'static str,
    inner: C,
}

impl<C: Combinator> Combinator for Field<C> {
    type Output = C::Output;
    fn run(&self, c: &mut Cursor<'_>) -> Result<C::Output, ParseError> {
        self.inner.run(c).map_err(|e| e.in_field(self.name))
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SoftWs;

impl Combinator for SoftWs {
    type Output = ();
    fn run(&self, c: &mut Cursor<'_>) -> Result<(), ParseError> {
        c.skip_hspace();
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct End;

impl Combinator for End {
    type Output = ();
    fn run(&self, c: &mut Cursor<'_>) -> Result<(), ParseError> {
        c.expect_end()
    }
}

/// Fail without consuming → `None`.
#[derive(Debug, Clone, Copy)]
pub struct Opt<C> {
    inner: C,
}

impl<C: Combinator> Combinator for Opt<C> {
    type Output = Option<C::Output>;
    fn run(&self, c: &mut Cursor<'_>) -> Result<Option<C::Output>, ParseError> {
        let mark = c.absolute_pos();
        match self.inner.run(c) {
            Ok(v) => Ok(Some(v)),
            Err(e) if e.is_empty_failure(c.absolute_pos(), mark) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

// ---------------------------------------------------------------------------
// FromSep — collection materialization (`{name:spec}`)
// ---------------------------------------------------------------------------

/// Build a collection by splitting the remaining cursor on `spec`.
pub trait FromSep: Sized {
    fn from_sep(c: &mut Cursor<'_>, spec: &str) -> Result<Self, ParseError>;
}

impl<T: Parse> FromSep for Vec<T> {
    fn from_sep(c: &mut Cursor<'_>, spec: &str) -> Result<Self, ParseError> {
        let sep = parse_spec(spec).map_err(|m| c.error(m))?;
        if let SepSpec::Exact { value, .. } = &sep
            && value.is_empty()
        {
            return Err(c.error("empty separator (use :glued)"));
        }
        match sep {
            SepSpec::Glued => glued_run(c, T::parse_from),
            _ => split_and_collect(c, &sep, |i| format!("[{i}]")),
        }
    }
}

impl<T: Parse + Eq + Hash> FromSep for HashSet<T> {
    fn from_sep(c: &mut Cursor<'_>, spec: &str) -> Result<Self, ParseError> {
        Ok(Vec::<T>::from_sep(c, spec)?.into_iter().collect())
    }
}

impl<T: Parse, const S: char> FromSep for Sep<T, S> {
    fn from_sep(c: &mut Cursor<'_>, spec: &str) -> Result<Self, ParseError> {
        Ok(Sep(Vec::<T>::from_sep(c, spec)?))
    }
}

impl<T: Parse> FromSep for Lines<T> {
    fn from_sep(c: &mut Cursor<'_>, spec: &str) -> Result<Self, ParseError> {
        Ok(Lines(Vec::<T>::from_sep(c, spec)?))
    }
}

// ---------------------------------------------------------------------------
// Constructors (what derive / hand code call)
// ---------------------------------------------------------------------------

pub fn lit(s: &'static str) -> Lit {
    Lit { lit: s }
}

pub fn value<T: Parse>() -> Value<T> {
    Value { _t: PhantomData }
}

pub fn value_until<T: Parse>(stop: &'static str) -> ValueUntil<T> {
    ValueUntil {
        stop,
        _t: PhantomData,
    }
}

pub fn sep_until<C: FromSep>(sep: &'static str, stop: &'static str) -> SepUntil<C> {
    SepUntil {
        sep,
        stop,
        _c: PhantomData,
    }
}

pub fn sep_rest<C: FromSep>(sep: &'static str) -> SepRest<C> {
    SepRest {
        sep,
        _c: PhantomData,
    }
}

pub fn field<C: Combinator>(name: &'static str, inner: C) -> Field<C> {
    Field { name, inner }
}

pub fn soft_ws() -> SoftWs {
    SoftWs
}

pub fn end() -> End {
    End
}

pub fn opt<C: Combinator>(inner: C) -> Opt<C> {
    Opt { inner }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Dir;
    use crate::parse::parse;

    #[test]
    fn comb_pair_pipe() {
        let mut c = Cursor::new("47|53");
        let a = field("a", value_until::<i32>("|")).run(&mut c).unwrap();
        let b = field("b", value::<i32>()).run(&mut c).unwrap();
        end().run(&mut c).unwrap();
        assert_eq!((a, b), (47, 53));
    }

    #[test]
    fn comb_sep_rest() {
        let mut c = Cursor::new("1,2,3");
        let v: Vec<i32> = field("v", sep_rest::<Vec<i32>>(",")).run(&mut c).unwrap();
        assert_eq!(v, vec![1, 2, 3]);
    }

    #[test]
    fn parser_sep_by_and_or() {
        let v = Parser::<i32>::of().sep_by(",").parse("10,20,30").unwrap();
        assert_eq!(v, vec![10, 20, 30]);

        let p = Parser::from_fn(|c| {
            lit("foo").run(c)?;
            Ok("foo")
        })
        .or(Parser::from_fn(|c| {
            lit("bar").run(c)?;
            Ok("bar")
        }));
        assert_eq!(p.parse("bar").unwrap(), "bar");
    }

    #[test]
    fn parser_ints() {
        assert_eq!(ints().parse("x=-3 y=10").unwrap(), vec![-3, 10]);
    }

    #[test]
    fn parser_opt() {
        let p = Parser::<i32>::of().opt();
        assert_eq!(p.parse("").unwrap(), None);
        assert_eq!(p.parse("7").unwrap(), Some(7));
    }

    #[test]
    fn value_until_keeps_line_col() {
        let mut c = Cursor::new("a\nxx|yy");
        lit("a\n").run(&mut c).unwrap();
        let err = value_until::<i32>("|").run(&mut c).unwrap_err();
        assert_eq!(err.line(), 2);
        assert_eq!(err.col(), 1);
    }

    #[test]
    fn sep_empty_csv_errors() {
        let _: Vec<i32> = parse("1,2,3");
        let mut c = Cursor::new("1,,2");
        assert!(sep_rest::<Vec<i32>>(",").run(&mut c).is_err());
    }

    #[test]
    fn glued_dirs() {
        let v = Parser::<Dir>::of().glued().parse("^>v<\n^").unwrap();
        assert_eq!(v, vec![Dir::N, Dir::E, Dir::S, Dir::W, Dir::N]);
    }

    #[test]
    fn sep_by_hws() {
        assert_eq!(
            Parser::<i32>::of().sep_by("hws").parse("1  2").unwrap(),
            vec![1, 2]
        );
        assert!(Parser::<i32>::of().sep_by("nl").parse("1\n2").is_err());
    }

    #[test]
    fn either_merges_expected() {
        let p = Parser::from_fn(|c| lit("foo").run(c)).or(Parser::from_fn(|c| lit("bar").run(c)));
        let err = p.parse("baz").unwrap_err();
        assert!(
            err.message.contains("one of") || err.message.contains("foo"),
            "{err}"
        );
    }
}
