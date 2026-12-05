//! Parse errors: offset + source + committed flag. Line/column/snippet are
//! computed only when shown.

use std::fmt;

/// Error produced by [`super::Parse`].
///
/// `source = None` is a detached semantic error (`ParseError::new("invalid turn")`)
/// and is not shown as position `1:1`. `source = Some("")` is a real empty input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    pub offset: usize,
    pub source: Option<String>,
    pub path: String,
    pub committed: bool,
}

impl ParseError {
    /// Detached semantic error (no source, no fake `1:1`).
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            offset: 0,
            source: None,
            path: String::new(),
            committed: false,
        }
    }

    /// Positioned error at an absolute byte offset into `source`.
    pub fn at(source: impl Into<String>, offset: usize, message: impl Into<String>) -> Self {
        let source = source.into();
        let offset = offset.min(source.len());
        Self {
            message: message.into(),
            offset,
            source: Some(source),
            path: String::new(),
            committed: false,
        }
    }

    pub fn line(&self) -> usize {
        self.line_col().0
    }

    pub fn col(&self) -> usize {
        self.line_col().1
    }

    pub fn snippet(&self) -> String {
        match &self.source {
            Some(text) => current_line_at(text, self.offset),
            None => String::new(),
        }
    }

    fn line_col(&self) -> (usize, usize) {
        match &self.source {
            Some(text) => super::cursor::line_col_at(text, self.offset),
            None => (1, 1),
        }
    }

    /// Prefix the field path (`rounds[2].cubes[0]`). An index segment that
    /// already starts with `[` is concatenated without a dot.
    pub fn in_field(mut self, field: &str) -> Self {
        self.path = if self.path.is_empty() {
            field.to_string()
        } else if self.path.starts_with('[') {
            format!("{field}{}", self.path)
        } else {
            format!("{field}.{}", self.path)
        };
        self
    }

    pub fn with_message(mut self, next: impl Into<String>) -> Self {
        self.message = next.into();
        self
    }

    pub fn with_path(mut self, next: impl Into<String>) -> Self {
        self.path = next.into();
        self
    }

    /// `|` / `.opt` must not try another branch.
    pub fn as_committed(mut self) -> Self {
        self.committed = true;
        self
    }

    /// `|` / `.opt` may retry from the same cursor.
    pub fn as_empty(mut self) -> Self {
        self.committed = false;
        self
    }

    /// Attach this error to `source` at `offset` if it has no source yet.
    pub fn positioned_if_detached(self, source: &str, offset: usize) -> Self {
        match self.source {
            Some(_) => self,
            None => Self::at(source.to_string(), offset, self.message)
                .with_path(self.path)
                .with_committed(self.committed),
        }
    }

    fn with_committed(mut self, committed: bool) -> Self {
        self.committed = committed;
        self
    }

    /// Empty failure for `opt` / `|` / `many` retry:
    /// `!committed && cursor.pos == mark`.
    pub fn is_empty_failure(&self, cursor_pos: usize, mark: usize) -> bool {
        !self.committed && cursor_pos == mark
    }

    /// Merge two failures: larger offset wins; equal offsets flatten
    /// `expected …` into `expected one of: A | B | C`. A semantic message
    /// (not starting with `expected`) is not mixed into that list.
    pub fn merge(e1: Self, e2: Self) -> Self {
        if e1.offset > e2.offset {
            e1
        } else if e2.offset > e1.offset {
            e2
        } else {
            merge_expected_at_same_offset(e1, e2)
        }
    }
}

fn expectation_body(message: &str) -> Option<&str> {
    const ONE_OF: &str = "expected one of: ";
    const EXPECTED: &str = "expected ";
    if let Some(rest) = message.strip_prefix(ONE_OF) {
        Some(rest)
    } else if let Some(rest) = message.strip_prefix(EXPECTED) {
        Some(rest)
    } else {
        None
    }
}

fn split_expectation_values(body: &str) -> Vec<String> {
    body.split('|')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn render_expected(values: &[String]) -> String {
    let mut distinct = Vec::new();
    for v in values {
        if !distinct.iter().any(|d: &String| d == v) {
            distinct.push(v.clone());
        }
    }
    match distinct.as_slice() {
        [] => "expected value".into(),
        [single] => format!("expected {single}"),
        many => format!("expected one of: {}", many.join(" | ")),
    }
}

fn preferred_base(e1: ParseError, e2: &ParseError) -> ParseError {
    match (&e1.source, &e2.source) {
        (Some(_), None) => e1,
        (None, Some(_)) => e2.clone(),
        _ => e1,
    }
}

fn choose_more_specific(e1: ParseError, e2: ParseError) -> ParseError {
    let msg1 = e1.message.clone();
    let msg2 = e2.message.clone();
    let (b1, b2) = (expectation_body(&msg1), expectation_body(&msg2));
    let base = preferred_base(e1, &e2);
    match (b1, b2) {
        (Some(_), None) => base.with_message(msg2),
        (None, Some(_)) => base.with_message(msg1),
        _ => base,
    }
}

fn merge_expected_at_same_offset(e1: ParseError, e2: ParseError) -> ParseError {
    let merged_path = if e1.path == e2.path {
        e1.path.clone()
    } else {
        String::new()
    };
    let (left, right) = (
        expectation_body(&e1.message).map(str::to_string),
        expectation_body(&e2.message).map(str::to_string),
    );
    match (left, right) {
        (Some(l), Some(r)) => {
            let values = {
                let mut v = split_expectation_values(&l);
                v.extend(split_expectation_values(&r));
                v
            };
            preferred_base(e1, &e2)
                .with_message(render_expected(&values))
                .with_path(merged_path)
        }
        _ => choose_more_specific(e1, e2).with_path(merged_path),
    }
}

pub(crate) fn current_line_at(source: &str, offset: usize) -> String {
    if source.is_empty() {
        return String::new();
    }
    let at = offset.min(source.len());
    let bytes = source.as_bytes();
    let mut lo = at;
    while lo > 0 && bytes[lo - 1] != b'\n' {
        lo -= 1;
    }
    let mut hi = at;
    while hi < source.len() && bytes[hi] != b'\n' {
        hi += 1;
    }
    source[lo..hi].to_string()
}

/// Keep long lines readable; return the shown text and a 1-based caret column.
fn fit_snippet(line: &str, col: usize, max: usize) -> (String, usize) {
    let chars: Vec<char> = line.chars().collect();
    let safe_col = col.max(1);
    if chars.len() <= max {
        return (line.to_string(), safe_col.min(chars.len() + 1));
    }
    let idx = safe_col.saturating_sub(1).min(chars.len());
    let preferred_start = idx.saturating_sub(max / 3);
    let start = preferred_start.min(chars.len().saturating_sub(max));
    let end = (start + max).min(chars.len());
    let prefix = if start > 0 { "…" } else { "" };
    let suffix = if end < chars.len() { "…" } else { "" };
    let shown: String = chars[start..end].iter().collect();
    let shown = format!("{prefix}{shown}{suffix}");
    let caret_col = (idx - start + prefix.chars().count() + 1).max(1);
    (shown, caret_col)
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.source {
            None => {
                let where_ = if self.path.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", self.path)
                };
                write!(f, "parse error{where_}: {}", self.message)
            }
            Some(_) => {
                let loc = format!("{}:{}", self.line(), self.col());
                let where_ = if self.path.is_empty() {
                    loc
                } else {
                    format!("{loc} ({})", self.path)
                };
                write!(f, "parse error at {where_}: {}", self.message)?;
                let snippet = self.snippet();
                if snippet.is_empty() {
                    return Ok(());
                }
                let (shown, caret_col) = fit_snippet(&snippet, self.col(), 80);
                let caret = format!("{:>width$}", "^", width = caret_col.max(1));
                write!(f, "\n{shown}\n{caret}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_and_caret() {
        let src = "aa\nxx blue\n";
        // line 2 col 3 = offset of ' ' after "xx"? "aa\n" = 3, then "xx blue"
        // col 3 on line 2 is the space (x=1, x=2, space=3) → offset 3+2 = 5
        let e = ParseError::at(src, 5, "expected Int").in_field("cnt");
        let s = e.to_string();
        assert!(s.contains("2:3 (cnt)"), "{s}");
        assert!(s.contains("xx blue"), "{s}");
        assert!(s.contains('^'), "{s}");
    }

    #[test]
    fn detached_has_no_fake_position() {
        let e = ParseError::new("invalid turn");
        let s = e.to_string();
        assert_eq!(s, "parse error: invalid turn");
        assert!(!s.contains("1:1"), "{s}");
    }

    #[test]
    fn in_field_index_has_no_dot() {
        let e = ParseError::new("x").in_field("[2]").in_field("rounds");
        assert_eq!(e.path, "rounds[2]");
    }

    #[test]
    fn merge_flattens_one_of() {
        let src = "zzz";
        let a = ParseError::at(src, 0, "expected foo");
        let b = ParseError::at(src, 0, "expected one of: bar | baz");
        let m = ParseError::merge(a, b);
        assert_eq!(m.message, "expected one of: foo | bar | baz");
    }

    #[test]
    fn merge_does_not_mix_semantic() {
        let src = "zzz";
        let a = ParseError::at(src, 0, "expected foo");
        let b = ParseError::at(src, 0, "invalid turn");
        let m = ParseError::merge(a, b);
        assert_eq!(m.message, "invalid turn");
    }
}
