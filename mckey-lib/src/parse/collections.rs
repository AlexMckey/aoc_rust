//! Collection wrappers and Layer-1 ladder for [`Vec`] / [`HashSet`].

use std::collections::HashSet;
use std::fmt;
use std::hash::Hash;
use std::ops::{Deref, DerefMut};

use super::cursor::Cursor;
use super::error::ParseError;
use super::sep::{SepSpec, choose_window, ladder_hint, split_ranges, strip_trailing_lfs_end};
use super::traits::{Parse, parse_window};

/// Collect `T` from half-open origin windows, attaching `[i]` to errors.
pub(crate) fn collect_windows<T: Parse>(
    origin: &str,
    ranges: &[(usize, usize)],
    path: impl Fn(usize) -> String,
) -> Result<Vec<T>, ParseError> {
    let mut out = Vec::with_capacity(ranges.len());
    for (i, &(lo, hi)) in ranges.iter().enumerate() {
        let v = parse_window::<T>(origin, lo, hi).map_err(|e| e.in_field(&path(i)))?;
        out.push(v);
    }
    Ok(out)
}

/// Split remaining window by `sep` and parse each chunk as `T`.
pub(crate) fn split_and_collect<T: Parse>(
    c: &mut Cursor<'_>,
    sep: &SepSpec,
    path: impl Fn(usize) -> String,
) -> Result<Vec<T>, ParseError> {
    let start = c.absolute_pos();
    let end = c.limit();
    let core_end = strip_trailing_lfs_end(c.origin(), start, end);
    let ranges = split_ranges(c.origin(), start, core_end, sep);
    match collect_windows(c.origin(), &ranges, path) {
        Ok(xs) => {
            c.advance_to_end();
            Ok(xs)
        }
        Err(e) => {
            c.restore(start);
            let started = e.committed || ranges.iter().any(|&(lo, hi)| hi > lo);
            Err(if started { e.as_committed() } else { e })
        }
    }
}

/// Repeat `p` with no separator. Newlines between items are skipped (wrapped paths).
pub(crate) fn glued_parse<T: Parse>(c: &mut Cursor<'_>) -> Result<Vec<T>, ParseError> {
    glued_run(c, T::parse_from)
}

pub(crate) fn glued_run<T>(
    c: &mut Cursor<'_>,
    mut parse_one: impl FnMut(&mut Cursor<'_>) -> Result<T, ParseError>,
) -> Result<Vec<T>, ParseError> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while !c.is_empty() {
        let before_skip = c.absolute_pos();
        c.skip_newlines();
        if c.is_empty() {
            break;
        }
        let mark = c.absolute_pos();
        match parse_one(c) {
            Ok(_) if c.absolute_pos() == mark => {
                c.restore(before_skip);
                break;
            }
            Ok(v) => {
                out.push(v);
                i += 1;
            }
            Err(e) => {
                if c.absolute_pos() == mark {
                    c.restore(before_skip);
                }
                let labeled = e.in_field(&format!("[{i}]"));
                return Err(if labeled.committed || c.absolute_pos() > before_skip {
                    labeled.as_committed()
                } else {
                    labeled
                });
            }
        }
    }
    Ok(out)
}

/// Layer-1 collection parse via the separator ladder.
fn list_from_ladder<T: Parse>(c: &mut Cursor<'_>) -> Result<Vec<T>, ParseError> {
    let start = c.absolute_pos();
    let end = c.limit();
    let core_end = strip_trailing_lfs_end(c.origin(), start, end);
    if core_end == start {
        c.advance_to_end();
        return Ok(Vec::new());
    }
    let sep = choose_window(c.origin(), start, core_end);
    let parsed = match &sep {
        SepSpec::Glued => {
            let mut sub = Cursor::from_window(c.origin(), start, core_end);
            match glued_parse::<T>(&mut sub) {
                Err(e) => Err(if e.committed || sub.absolute_pos() > start {
                    e.as_committed()
                } else {
                    e
                }),
                Ok(xs) => match sub.expect_end_exact() {
                    Err(e) => Err(e.as_committed()),
                    Ok(()) => Ok(xs),
                },
            }
        }
        _ => {
            let ranges = split_ranges(c.origin(), start, core_end, &sep);
            collect_windows(c.origin(), &ranges, |i| format!("[{i}]")).map_err(|e| e.as_committed())
        }
    };
    match parsed {
        Ok(xs) => {
            c.advance_to_end();
            Ok(xs)
        }
        Err(e) => {
            let msg = format!("{}; {}", e.message, ladder_hint(&sep));
            Err(e.with_message(msg))
        }
    }
}

impl<T: Parse> Parse for Vec<T> {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        list_from_ladder(c)
    }
}

impl<T: Parse + Eq + Hash> Parse for HashSet<T> {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        Ok(Vec::<T>::parse_from(c)?.into_iter().collect())
    }
}

// --- Lines -------------------------------------------------------------------

/// `Vec<T>` split on `\n` (empty lines dropped). Override when the ladder would pick blocks.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Lines<T>(pub Vec<T>);

impl<T> Lines<T> {
    pub fn into_inner(self) -> Vec<T> {
        self.0
    }
}

impl<T> Default for Lines<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T> Deref for Lines<T> {
    type Target = Vec<T>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for Lines<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T> From<Lines<T>> for Vec<T> {
    fn from(v: Lines<T>) -> Self {
        v.0
    }
}

impl<T> From<Vec<T>> for Lines<T> {
    fn from(v: Vec<T>) -> Self {
        Self(v)
    }
}

impl<T> IntoIterator for Lines<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Lines<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<T: fmt::Debug> fmt::Debug for Lines<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Lines").field(&self.0).finish()
    }
}

impl<T: Parse> Parse for Lines<T> {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        Ok(Lines(split_and_collect(
            c,
            &SepSpec::Newline { drop_empty: true },
            |i| format!("line[{i}]"),
        )?))
    }
}

// --- Blocks ------------------------------------------------------------------

/// `Vec<T>` split on blank lines (`\n\n`).
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Blocks<T>(pub Vec<T>);

impl<T> Blocks<T> {
    pub fn into_inner(self) -> Vec<T> {
        self.0
    }
}

impl<T> Default for Blocks<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T> Deref for Blocks<T> {
    type Target = Vec<T>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for Blocks<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T> From<Blocks<T>> for Vec<T> {
    fn from(v: Blocks<T>) -> Self {
        v.0
    }
}

impl<T> IntoIterator for Blocks<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<T: fmt::Debug> fmt::Debug for Blocks<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Blocks").field(&self.0).finish()
    }
}

impl<T: Parse> Parse for Blocks<T> {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        Ok(Blocks(split_and_collect(
            c,
            &SepSpec::Blank { drop_empty: true },
            |i| format!("block[{i}]"),
        )?))
    }
}

// --- Sep ---------------------------------------------------------------------

/// `Vec<T>` split on a single-character separator. Override when the ladder would pick `\n`.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Sep<T, const S: char>(pub Vec<T>);

impl<T, const S: char> Sep<T, S> {
    pub fn into_inner(self) -> Vec<T> {
        self.0
    }
}

impl<T, const S: char> Default for Sep<T, S> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T, const S: char> Deref for Sep<T, S> {
    type Target = Vec<T>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T, const S: char> DerefMut for Sep<T, S> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T, const S: char> From<Sep<T, S>> for Vec<T> {
    fn from(v: Sep<T, S>) -> Self {
        v.0
    }
}

impl<T, const S: char> From<Vec<T>> for Sep<T, S> {
    fn from(v: Vec<T>) -> Self {
        Self(v)
    }
}

impl<T, const S: char> IntoIterator for Sep<T, S> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<T: fmt::Debug, const S: char> fmt::Debug for Sep<T, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Sep").field(&S).field(&self.0).finish()
    }
}

impl<T: Parse, const S: char> Parse for Sep<T, S> {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        let spec = SepSpec::Exact {
            value: S.to_string(),
            drop_empty: false,
            pad_hws: false,
        };
        Ok(Sep(split_and_collect(c, &spec, |i| {
            format!("sep[{i}/{S}]")
        })?))
    }
}

// --- Digits / Bits -----------------------------------------------------------

/// Digit characters → `Vec<u8>` (0–9).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Digits(pub Vec<u8>);

impl Digits {
    pub fn into_inner(self) -> Vec<u8> {
        self.0
    }
}

impl Deref for Digits {
    type Target = Vec<u8>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Parse for Digits {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        let mark = c.absolute_pos();
        let r = c.rest();
        let mut out = Vec::new();
        let mut n = 0usize;
        for ch in r.chars() {
            if ch.is_ascii_digit() {
                out.push((ch as u8) - b'0');
                n += ch.len_utf8();
            } else {
                break;
            }
        }
        if out.is_empty() {
            c.restore(mark);
            return Err(c.error("expected digits"));
        }
        c.advance(n);
        Ok(Digits(out))
    }
}

/// `#` / `.` (and `1`/`0`) → `Vec<bool>` (`true` = `#`/`1`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Bits(pub Vec<bool>);

impl Bits {
    pub fn into_inner(self) -> Vec<bool> {
        self.0
    }
}

impl Deref for Bits {
    type Target = Vec<bool>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Parse for Bits {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        let mark = c.absolute_pos();
        let r = c.rest();
        let mut out = Vec::new();
        let mut n = 0usize;
        for ch in r.chars() {
            match ch {
                '#' | '1' => {
                    out.push(true);
                    n += 1;
                }
                '.' | '0' => {
                    out.push(false);
                    n += 1;
                }
                _ => break,
            }
        }
        if out.is_empty() {
            c.restore(mark);
            return Err(c.error("expected bits (#. or 10)"));
        }
        c.advance(n);
        Ok(Bits(out))
    }
}

/// Line-oriented set: same as [`Lines`] but collected into a [`HashSet`].
#[derive(Clone)]
pub struct LineSet<T: Eq + Hash>(pub HashSet<T>);

impl<T: Eq + Hash> LineSet<T> {
    pub fn into_inner(self) -> HashSet<T> {
        self.0
    }
}

impl<T: Eq + Hash> Default for LineSet<T> {
    fn default() -> Self {
        Self(HashSet::new())
    }
}

impl<T: Eq + Hash> Deref for LineSet<T> {
    type Target = HashSet<T>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Eq + Hash + fmt::Debug> fmt::Debug for LineSet<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("LineSet").field(&self.0).finish()
    }
}

impl<T: Parse + Eq + Hash> Parse for LineSet<T> {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        let Lines(v) = Lines::<T>::parse_from(c)?;
        Ok(LineSet(v.into_iter().collect()))
    }
}

impl Parse for crate::grid::CharGrid {
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError> {
        let start = c.absolute_pos();
        let text = c.take_rest();
        if text.is_empty() {
            return Ok(crate::grid::CharGrid::empty());
        }
        let lines: Vec<&str> = text.lines().collect();
        if lines.is_empty() {
            return Ok(crate::grid::CharGrid::empty());
        }
        let width = lines[0].len();
        if let Some((i, row)) = lines.iter().enumerate().find(|(_, r)| r.len() != width) {
            let offset = start + lines.iter().take(i).map(|l| l.len() + 1).sum::<usize>();
            c.restore(offset.min(c.limit()));
            return Err(c.error(format!(
                "ragged grid: row {} has width {}, expected {width}",
                i + 1,
                row.len()
            )));
        }
        crate::grid::CharGrid::from_lines(lines).map_err(|e| {
            c.restore(start);
            c.error(format!("grid: {e}"))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Dir;
    use crate::parse::parse;

    #[test]
    fn ladder_lines_pairs() {
        let v: Vec<(i32, i32)> = parse("3   4\n1  2\n");
        assert_eq!(v, vec![(3, 4), (1, 2)]);
    }

    #[test]
    fn ladder_csv_trailing_nl() {
        let v: Vec<i32> = parse("1,2,3\n");
        assert_eq!(v, vec![1, 2, 3]);
    }

    #[test]
    fn ladder_comma_beats_space() {
        let v: Vec<i32> = parse("1, 2, 3");
        assert_eq!(v, vec![1, 2, 3]);
    }

    #[test]
    fn ladder_nested() {
        let v: Vec<Vec<i32>> = parse("7 6 4\n1 2 7");
        assert_eq!(v, vec![vec![7, 6, 4], vec![1, 2, 7]]);
    }

    #[test]
    fn comma_keeps_empty_is_error() {
        assert!(Vec::<i32>::parse("1,,2").is_err());
    }

    #[test]
    fn lines_wrapper_drops_empty() {
        let v: Lines<i32> = parse("1\n\n2");
        assert_eq!(v.0, vec![1, 2]);
    }

    #[test]
    fn sep_csv() {
        let v: Sep<i32, ','> = parse("1,2,3");
        assert_eq!(v.0, vec![1, 2, 3]);
    }

    #[test]
    fn blocks_two() {
        let v: Blocks<Lines<i32>> = parse("1\n2\n\n3\n4");
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].0, vec![1, 2]);
        assert_eq!(v[1].0, vec![3, 4]);
    }

    #[test]
    fn digits_bits() {
        let d: Digits = parse("908");
        assert_eq!(d.0, vec![9, 0, 8]);
        let b: Bits = parse(".#.#");
        assert_eq!(b.0, vec![false, true, false, true]);
    }

    #[test]
    fn ladder_glued_dirs() {
        let v: Vec<Dir> = parse("^>v<");
        assert_eq!(v, vec![Dir::N, Dir::E, Dir::S, Dir::W]);
        assert!(Vec::<Dir>::parse("^>v<x").is_err());
    }

    #[test]
    fn leading_space_is_not_skipped() {
        assert!(i32::parse(" 42").is_err());
    }
}
