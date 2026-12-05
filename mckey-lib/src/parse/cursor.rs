//! Windowed cursor: `[pos, limit)` into a newline-normalized origin.
//!
//! `base` is the left edge of this window: [`restore`](Cursor::restore) cannot
//! move left of it.

use super::error::ParseError;

/// Mutable view into remaining input.
///
/// Holds an absolute `[pos, lim)` window into a newline-normalized origin so
/// sub-parses keep real line/column positions without copying the source.
#[derive(Debug, Clone)]
pub struct Cursor<'a> {
    origin: &'a str,
    pos: usize,
    lim: usize,
    base: usize,
}

impl<'a> Cursor<'a> {
    /// Cursor over already-LF input. Prefer [`super::Parse::parse`], which normalizes CRLF.
    pub fn new(input: &'a str) -> Self {
        Self::from_normalized(input)
    }

    /// Window over the whole already-normalized string.
    pub fn from_normalized(input: &'a str) -> Self {
        Self {
            origin: input,
            pos: 0,
            lim: input.len(),
            base: 0,
        }
    }

    /// Sub-window `[from, until)` of `origin` (already LF-normalized).
    /// The new window's base is `from` (clamped).
    pub fn from_window(origin: &'a str, from: usize, until: usize) -> Self {
        let lim_src = origin.len();
        let lo = from.min(lim_src);
        let hi = until.min(lim_src).max(lo);
        Self {
            origin,
            pos: lo,
            lim: hi,
            base: lo,
        }
    }

    pub fn origin(&self) -> &'a str {
        self.origin
    }

    pub fn limit(&self) -> usize {
        self.lim
    }

    pub fn base(&self) -> usize {
        self.base
    }

    pub fn remaining(&self) -> usize {
        self.lim.saturating_sub(self.pos)
    }

    pub fn is_empty(&self) -> bool {
        self.pos >= self.lim
    }

    /// Absolute byte offset in `origin`.
    pub fn absolute_pos(&self) -> usize {
        self.pos
    }

    /// Remaining window. Prefer index-based methods on hot paths.
    pub fn rest(&self) -> &'a str {
        &self.origin[self.pos..self.lim]
    }

    pub fn peek(&self) -> &'a str {
        self.rest()
    }

    pub fn peek_n(&self, n: usize) -> &'a str {
        let hi = (self.pos + n).min(self.lim);
        &self.origin[self.pos..hi]
    }

    /// Character at byte offset `rel` from the current position.
    ///
    /// Panics if `rel` is outside the remaining window or not on a char boundary.
    pub fn char_at(&self, rel: usize) -> char {
        assert!(rel < self.remaining(), "char_at outside cursor window");
        let i = self.pos + rel;
        assert!(
            self.origin.is_char_boundary(i),
            "char_at not on a char boundary"
        );
        self.origin[i..].chars().next().expect("char_at")
    }

    pub fn starts_with(&self, lit: &str) -> bool {
        self.rest().starts_with(lit)
    }

    pub fn line_col(&self) -> (usize, usize) {
        line_col_at(self.origin, self.pos)
    }

    pub fn current_line(&self) -> &'a str {
        let bytes = self.origin.as_bytes();
        let mut lo = self.pos;
        while lo > 0 && bytes[lo - 1] != b'\n' {
            lo -= 1;
        }
        let mut hi = self.pos;
        while hi < self.origin.len() && bytes[hi] != b'\n' {
            hi += 1;
        }
        &self.origin[lo..hi]
    }

    pub fn error(&self, message: impl Into<String>) -> ParseError {
        self.error_at(self.pos, message)
    }

    pub fn error_at(&self, abs_pos: usize, message: impl Into<String>) -> ParseError {
        let at = abs_pos.max(self.base).min(self.lim);
        ParseError::at(self.origin.to_string(), at, message)
    }

    /// Skip Unicode whitespace.
    pub fn skip_ws(&mut self) {
        let r = self.rest();
        let n = r
            .char_indices()
            .find(|(_, c)| !c.is_whitespace())
            .map(|(i, _)| i)
            .unwrap_or(r.len());
        self.pos += n;
    }

    /// Skip horizontal spaces/tabs only (not newlines).
    pub fn skip_hspace(&mut self) {
        let bytes = self.origin.as_bytes();
        while self.pos < self.lim && (bytes[self.pos] == b' ' || bytes[self.pos] == b'\t') {
            self.pos += 1;
        }
    }

    /// Skip newline characters only.
    pub fn skip_newlines(&mut self) {
        let bytes = self.origin.as_bytes();
        while self.pos < self.lim && bytes[self.pos] == b'\n' {
            self.pos += 1;
        }
    }

    /// Require at least one horizontal space/tab.
    pub fn expect_hspace(&mut self) -> Result<(), ParseError> {
        let before = self.pos;
        self.skip_hspace();
        if self.pos == before {
            Err(self.error("expected horizontal whitespace"))
        } else {
            Ok(())
        }
    }

    /// Require at least one whitespace char.
    pub fn expect_ws(&mut self) -> Result<(), ParseError> {
        let before = self.pos;
        self.skip_ws();
        if self.pos == before {
            Err(self.error("expected whitespace"))
        } else {
            Ok(())
        }
    }

    /// Match exact literal at the current position (no auto-ws).
    pub fn expect_literal(&mut self, lit: &str) -> Result<(), ParseError> {
        if self.starts_with(lit) {
            self.pos += lit.len();
            Ok(())
        } else {
            Err(self.error(format!(
                "expected literal {}, got {}",
                preview(lit, 16),
                preview(self.peek_n(lit.len().max(8)), 16)
            )))
        }
    }

    /// Word at the current character — no skip.
    pub fn take_word_here(&mut self) -> Result<&'a str, ParseError> {
        if self.is_empty() || self.rest().starts_with(|c: char| c.is_whitespace()) {
            return Err(self.error("expected word"));
        }
        let r = self.rest();
        let n = r
            .char_indices()
            .find(|(_, c)| c.is_whitespace())
            .map(|(i, _)| i)
            .unwrap_or(r.len());
        let word = &r[..n];
        self.pos += n;
        Ok(word)
    }

    /// Take the next run of non-whitespace characters (skips leading horizontal space).
    pub fn take_word(&mut self) -> Result<&'a str, ParseError> {
        let mark = self.pos;
        self.skip_hspace();
        match self.take_word_here() {
            Ok(w) => Ok(w),
            Err(e) => {
                self.restore(mark);
                Err(e)
            }
        }
    }

    /// Consume the current physical line, not including the terminator.
    /// An empty window is a valid blank line (needed for `{rows:\n}`).
    pub fn take_line(&mut self) -> Result<&'a str, ParseError> {
        if self.is_empty() {
            return Ok("");
        }
        let r = self.rest();
        match r.find('\n') {
            None => {
                self.pos = self.lim;
                Ok(r)
            }
            Some(n) => {
                let line = &r[..n];
                self.pos += n + 1;
                Ok(line)
            }
        }
    }

    /// Consume and return all remaining input in this window.
    pub fn take_rest(&mut self) -> &'a str {
        let r = self.rest();
        self.pos = self.lim;
        r
    }

    /// Independent cursor at the same absolute position (speculative parse).
    pub fn fork(&self) -> Self {
        self.clone()
    }

    /// Narrow this cursor to `[from, until)` (absolute offsets).
    /// Clamped to `[base, lim)`; the new window's base is the clamped `from`.
    pub fn window(&self, from: usize, until: usize) -> Self {
        let lo = from.max(self.base).min(self.lim);
        let hi = until.max(lo).min(self.lim);
        Self {
            origin: self.origin,
            pos: lo,
            lim: hi,
            base: lo,
        }
    }

    /// Advance by `n` bytes (must be on a char boundary).
    ///
    /// `n` must fit in the remaining window (`0 <= n <= remaining`).
    /// To consume the rest, use `advance(remaining)`.
    pub fn advance(&mut self, n: usize) {
        assert!(
            n <= self.remaining(),
            "advance outside cursor window ({n} > remaining {})",
            self.remaining()
        );
        self.pos += n;
    }

    pub fn advance_to_end(&mut self) {
        self.pos = self.lim;
    }

    /// Restore `pos` to a previously saved absolute offset in this window.
    /// `saved` must come from this cursor before the parse being undone
    /// (`base <= saved <= lim`).
    pub fn restore(&mut self, saved: usize) {
        assert!(
            saved >= self.base && saved <= self.lim,
            "restore out of window (saved={saved}, base={}, lim={})",
            self.base,
            self.lim
        );
        self.pos = saved;
    }

    /// Isolate the fragment before `pat`. The sub-cursor's base is the fragment
    /// start. `pat` is consumed on this cursor.
    ///
    /// An empty `pat` is an error (`use :glued`).
    pub fn take_until_window(&mut self, pat: &str) -> Result<Cursor<'a>, ParseError> {
        if pat.is_empty() {
            return Err(self.error("stop literal must be non-empty (use :glued for no separator)"));
        }
        match self.index_of_in_window(pat) {
            None => Err(self.error(format!(
                "expected to find {} in {}",
                preview(pat, 16),
                preview(self.peek_n(40), 40)
            ))),
            Some(i) => {
                let sub = Cursor {
                    origin: self.origin,
                    pos: self.pos,
                    lim: i,
                    base: self.pos,
                };
                self.pos = i + pat.len();
                Ok(sub)
            }
        }
    }

    /// Find `pat` in the window; return text before it and advance past `pat`.
    pub fn take_until_literal(&mut self, pat: &str) -> Result<&'a str, ParseError> {
        Ok(self.take_until_window(pat)?.rest())
    }

    /// Split the remaining window by `sep` spec and parse each slice in place.
    pub fn take_sep<T>(
        &mut self,
        spec: &str,
        mut f: impl FnMut(Cursor<'a>) -> Result<T, ParseError>,
    ) -> Result<Vec<T>, ParseError> {
        use super::sep::{parse_spec, split_ranges, strip_trailing_lfs_end};
        let sep = parse_spec(spec).map_err(|m| self.error(m))?;
        if let super::sep::SepSpec::Exact { value, .. } = &sep
            && value.is_empty()
        {
            return Err(self.error("empty separator (use :glued)"));
        }
        let start = self.pos;
        let core_end = strip_trailing_lfs_end(self.origin, start, self.lim);
        let ranges = split_ranges(self.origin, start, core_end, &sep);
        self.pos = self.lim;
        let mut out = Vec::with_capacity(ranges.len());
        for (lo, hi) in ranges {
            out.push(f(Cursor::from_window(self.origin, lo, hi))?);
        }
        Ok(out)
    }

    /// Trailing newlines are allowed (AoC files always end with LF).
    pub fn expect_end(&mut self) -> Result<(), ParseError> {
        self.skip_newlines();
        if !self.is_empty() {
            Err(self.error(format!(
                "unexpected trailing input: {}",
                preview(self.peek_n(40), 40)
            )))
        } else {
            Ok(())
        }
    }

    /// Nothing may remain, including a trailing newline.
    pub fn expect_end_exact(&mut self) -> Result<(), ParseError> {
        if !self.is_empty() {
            Err(self.error(format!(
                "unexpected trailing input: {}",
                preview(self.peek_n(40), 40)
            )))
        } else {
            Ok(())
        }
    }

    fn index_of_in_window(&self, pat: &str) -> Option<usize> {
        let i = self.origin[self.pos..self.lim].find(pat)?;
        let abs = self.pos + i;
        if abs + pat.len() <= self.lim {
            Some(abs)
        } else {
            None
        }
    }
}

/// Single CRLF/CR → LF conversion used by every top-level parse.
pub fn normalize_newlines(s: &str) -> String {
    if !s.as_bytes().contains(&b'\r') {
        s.to_string()
    } else {
        s.replace("\r\n", "\n").replace('\r', "\n")
    }
}

pub fn preview(s: &str, max: usize) -> String {
    let mut shown = String::new();
    let mut count = 0usize;
    for ch in s.chars() {
        if count >= max {
            break;
        }
        match ch {
            '\n' => shown.push_str("\\n"),
            '\r' => shown.push_str("\\r"),
            '\t' => shown.push_str("\\t"),
            '\\' => shown.push_str("\\\\"),
            '"' => shown.push_str("\\\""),
            c if c.is_control() => shown.push_str(&format!("\\u{:04x}", c as u32)),
            c => shown.push(c),
        }
        count += 1;
    }
    let suffix = if s.chars().count() > max { "…" } else { "" };
    format!("\"{shown}{suffix}\"")
}

pub(crate) fn line_col_at(s: &str, byte: usize) -> (usize, usize) {
    let byte = byte.min(s.len());
    let mut line = 1usize;
    let mut col = 1usize;
    for (i, ch) in s.char_indices() {
        if i >= byte {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_until_and_word() {
        let mut c = Cursor::new("Game 42: rest");
        c.expect_literal("Game ").unwrap();
        assert_eq!(c.take_until_literal(": ").unwrap(), "42");
        assert_eq!(c.take_rest(), "rest");

        let mut c = Cursor::new("red blue");
        assert_eq!(c.take_word().unwrap(), "red");
        assert_eq!(c.take_word().unwrap(), "blue");
    }

    #[test]
    fn take_word_here_does_not_skip() {
        let mut c = Cursor::new(" red");
        assert!(c.take_word_here().is_err());
    }

    #[test]
    fn take_line_keeps_trailing_spaces() {
        let mut c = Cursor::new("ab  \ncd");
        assert_eq!(c.take_line().unwrap(), "ab  ");
        assert_eq!(c.take_line().unwrap(), "cd");
        assert_eq!(c.take_line().unwrap(), "");
    }

    #[test]
    fn take_line_empty_window_is_blank() {
        let mut c = Cursor::from_window("x\n\ny", 2, 2);
        assert_eq!(c.take_line().unwrap(), "");
    }

    #[test]
    fn window_keeps_absolute_line_col() {
        let origin = "a\nxx";
        let c = Cursor::from_window(origin, 2, 4);
        assert_eq!(c.line_col(), (2, 1));
        assert_eq!(c.rest(), "xx");
        assert_eq!(c.base(), 2);
    }

    #[test]
    fn exact_newline_literal() {
        let mut c = Cursor::new("a\n\nb");
        c.expect_literal("a").unwrap();
        c.expect_literal("\n\n").unwrap();
        assert_eq!(c.rest(), "b");
    }

    #[test]
    fn expect_end_allows_trailing_newlines() {
        let mut c = Cursor::new("42\n\n");
        c.expect_literal("42").unwrap();
        c.expect_end().unwrap();
        let mut c = Cursor::new("42\n");
        c.expect_literal("42").unwrap();
        assert!(c.expect_end_exact().is_err());
    }

    #[test]
    fn empty_stop_is_error() {
        let mut c = Cursor::new("abc");
        let err = c.take_until_window("").unwrap_err();
        assert!(err.message.contains(":glued"), "{err}");
        assert_eq!(c.absolute_pos(), 0);
    }

    #[test]
    fn restore_cannot_go_before_base() {
        let mut c = Cursor::from_window("abcdef", 2, 5);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            c.restore(0);
        }));
        assert!(result.is_err());
    }

    #[test]
    fn preview_escapes_controls() {
        assert_eq!(preview("a\nb", 16), "\"a\\nb\"");
        assert_eq!(preview("\t", 16), "\"\\t\"");
    }

    #[test]
    fn char_at_inside_window() {
        let c = Cursor::new("ab");
        assert_eq!(c.char_at(0), 'a');
        assert_eq!(c.char_at(1), 'b');
    }
}
