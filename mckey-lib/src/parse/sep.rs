//! How a collection window is split.
//!
//! Closed language used by `{field:spec}`, [`super::Parser::sep_by`], and the
//! Layer-1 ladder. Named specs drop empty chunks. Quoted / other literals are
//! exact and keep empties.
//!
//! Named `Sep<T, S>` (the `Vec` wrapper) is a different type — this is the
//! separator spec, re-exported as [`SepSpec`].

use super::cursor::preview;

/// Collection-split spec (Scala `Sep`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SepSpec {
    /// Exact string. Empty chunks are kept unless `drop_empty`.
    /// `pad_hws` trims one run of spaces/tabs from each chunk edge (Layer-1 comma).
    Exact {
        value: String,
        drop_empty: bool,
        pad_hws: bool,
    },
    /// A run of horizontal whitespace (space / tab). Empty chunks are dropped.
    Hws,
    /// One newline. Interior empty lines are kept unless `drop_empty`.
    Newline { drop_empty: bool },
    /// Blank line (`\n\n`); extra LFs are consumed.
    Blank { drop_empty: bool },
    /// No split: repeat the element parser. Newlines between items are skipped.
    Glued,
}

impl SepSpec {
    pub fn drops_empty(&self) -> bool {
        match self {
            SepSpec::Exact { drop_empty, .. } => *drop_empty,
            SepSpec::Hws => true,
            SepSpec::Newline { drop_empty } | SepSpec::Blank { drop_empty } => *drop_empty,
            SepSpec::Glued => false,
        }
    }

    pub fn with_drop_empty(self, drop: bool) -> Self {
        match self {
            SepSpec::Exact { value, pad_hws, .. } => SepSpec::Exact {
                value,
                drop_empty: drop,
                pad_hws,
            },
            SepSpec::Newline { .. } => SepSpec::Newline { drop_empty: drop },
            SepSpec::Blank { .. } => SepSpec::Blank { drop_empty: drop },
            other => other,
        }
    }

    /// Canonical string used in errors and `choose_separator`.
    pub fn key(&self) -> &str {
        match self {
            SepSpec::Exact { value, .. } => value,
            SepSpec::Hws => "hws",
            SepSpec::Newline { drop_empty: true } => "line",
            SepSpec::Newline { drop_empty: false } => "\n",
            SepSpec::Blank { drop_empty: true } => "blocks",
            SepSpec::Blank { drop_empty: false } => "\n\n",
            SepSpec::Glued => "glued",
        }
    }
}

fn comma_ladder() -> SepSpec {
    SepSpec::Exact {
        value: ",".into(),
        drop_empty: false,
        pad_hws: true,
    }
}

/// Parse `{field:spec}` / `.sep_by(spec)` language.
pub fn parse_spec(raw: &str) -> Result<SepSpec, String> {
    if raw.is_empty() {
        return Err(
            "empty separator after ':' (use :glued, :hws, :line, :blocks, :comma, or a literal)"
                .into(),
        );
    }
    let first = raw.chars().next().unwrap();
    if first == '\'' || first == '"' {
        return read_quoted(raw, first).map(|value| SepSpec::Exact {
            value,
            drop_empty: false,
            pad_hws: false,
        });
    }
    parse_bare(raw)
}

fn parse_bare(raw: &str) -> Result<SepSpec, String> {
    match raw {
        "hws" => Ok(SepSpec::Hws),
        "line" => Ok(SepSpec::Newline { drop_empty: true }),
        "blocks" => Ok(SepSpec::Blank { drop_empty: true }),
        "glued" => Ok(SepSpec::Glued),
        "comma" => Ok(comma_ladder()),
        "ws" | "nl" | "lines" | "blank" => Err(format!(
            "'{raw}' is not a separator spec; use :hws, :line, :blocks, :glued, :comma, or a quoted/exact literal"
        )),
        other => {
            if other.is_empty() {
                Err("empty separator (use :glued)".into())
            } else {
                Ok(SepSpec::Exact {
                    value: other.to_string(),
                    drop_empty: false,
                    pad_hws: false,
                })
            }
        }
    }
}

fn read_quoted(raw: &str, q: char) -> Result<String, String> {
    let mut chars = raw.chars();
    chars.next();
    let mut sb = String::new();
    let mut closed = false;
    while let Some(c) = chars.next() {
        if c == q {
            closed = true;
            break;
        }
        if c == '\\' {
            match chars.next() {
                Some('n') => sb.push('\n'),
                Some('t') => sb.push('\t'),
                Some('\\') => sb.push('\\'),
                Some(n) if n == q => sb.push(n),
                Some('r') => {
                    return Err(
                        "\\r separator is unavailable because input newlines are normalized to \\n"
                            .into(),
                    );
                }
                Some(n) => {
                    return Err(format!(
                        "unknown escape '\\{n}' in quoted separator (use \\n, \\t, \\\\)"
                    ));
                }
                None => return Err(format!("unclosed {q}-quoted separator")),
            }
        } else {
            sb.push(c);
        }
    }
    if !closed {
        return Err(format!("unclosed {q}-quoted separator"));
    }
    let rest: String = chars.collect();
    if !rest.is_empty() {
        return Err(format!("trailing junk after separator: '{rest}'"));
    }
    if sb.is_empty() {
        return Err("empty quoted separator (use :glued)".into());
    }
    Ok(sb)
}

/// Strongest ladder separator present in an already LF-normalized core fragment.
pub fn choose(core: &str) -> SepSpec {
    choose_window(core, 0, core.len())
}

pub fn choose_window(origin: &str, from: usize, until: usize) -> SepSpec {
    if contains_at(origin, from, until, b'\n', b'\n') {
        SepSpec::Blank { drop_empty: true }
    } else if contains_char(origin, from, until, b'\n') {
        SepSpec::Newline { drop_empty: true }
    } else if contains_char(origin, from, until, b',') {
        comma_ladder()
    } else if exists_hspace(origin, from, until) {
        SepSpec::Hws
    } else {
        SepSpec::Glued
    }
}

fn contains_char(origin: &str, from: usize, until: usize, ch: u8) -> bool {
    origin.as_bytes()[from..until].contains(&ch)
}

fn contains_at(origin: &str, from: usize, until: usize, a: u8, b: u8) -> bool {
    let bytes = origin.as_bytes();
    let mut i = from;
    while i + 1 < until {
        if bytes[i] == a && bytes[i + 1] == b {
            return true;
        }
        i += 1;
    }
    false
}

fn exists_hspace(origin: &str, from: usize, until: usize) -> bool {
    origin.as_bytes()[from..until]
        .iter()
        .any(|&ch| is_hspace_byte(ch))
}

#[inline]
pub fn is_hspace_byte(ch: u8) -> bool {
    ch == b' ' || ch == b'\t'
}

/// Exclusive end after stripping trailing LFs in `[from, until)`.
pub fn strip_trailing_lfs_end(origin: &str, from: usize, until: usize) -> usize {
    let bytes = origin.as_bytes();
    let mut end = until;
    while end > from && bytes[end - 1] == b'\n' {
        end -= 1;
    }
    end
}

#[allow(dead_code)]
pub fn strip_trailing_lfs(s: &str) -> &str {
    let end = strip_trailing_lfs_end(s, 0, s.len());
    &s[..end]
}

/// Half-open `[from, until)` ranges. `origin` must already be LF-normalized.
pub fn split_ranges(origin: &str, from: usize, until: usize, sep: &SepSpec) -> Vec<(usize, usize)> {
    match sep {
        SepSpec::Glued => {
            if until > from {
                vec![(from, until)]
            } else {
                Vec::new()
            }
        }
        SepSpec::Hws => split_hws(origin, from, until),
        SepSpec::Newline { drop_empty } => split_newline(origin, from, until, *drop_empty),
        SepSpec::Blank { drop_empty } => split_blank(origin, from, until, *drop_empty),
        SepSpec::Exact {
            value,
            drop_empty,
            pad_hws,
        } => split_exact(origin, from, until, value, *drop_empty, *pad_hws),
    }
}

fn split_hws(origin: &str, from: usize, until: usize) -> Vec<(usize, usize)> {
    let bytes = origin.as_bytes();
    let mut out = Vec::new();
    let mut i = from;
    while i < until {
        while i < until && is_hspace_byte(bytes[i]) {
            i += 1;
        }
        if i < until {
            let start = i;
            while i < until && !is_hspace_byte(bytes[i]) {
                i += 1;
            }
            out.push((start, i));
        }
    }
    out
}

fn split_newline(origin: &str, from: usize, until: usize, drop_empty: bool) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = from;
    while i <= until {
        let rel = origin[i..until].find('\n');
        let end = match rel {
            Some(n) => i + n,
            None => until,
        };
        if !drop_empty || end > i {
            out.push((i, end));
        }
        match rel {
            Some(n) => i = i + n + 1,
            None => i = until + 1,
        }
    }
    out
}

fn split_blank(origin: &str, from: usize, until: usize, drop_empty: bool) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = from;
    while i <= until {
        let blank = index_of_blank_line(origin, i, until);
        let end = blank.unwrap_or(until);
        if !drop_empty || end > i {
            out.push((i, end));
        }
        match blank {
            None => i = until + 1,
            Some(b) => {
                let bytes = origin.as_bytes();
                let mut j = b;
                while j < until && bytes[j] == b'\n' {
                    j += 1;
                }
                i = j;
            }
        }
    }
    out
}

fn split_exact(
    origin: &str,
    from: usize,
    until: usize,
    value: &str,
    drop_empty: bool,
    pad_hws: bool,
) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let n = value.len();
    if n == 0 {
        let (lo, hi) = trim_hws(origin, from, until, pad_hws);
        if !drop_empty || hi > lo {
            out.push((lo, hi));
        }
        return out;
    }
    let mut i = from;
    while i <= until {
        let found = origin[i..until].find(value).map(|k| i + k);
        let in_window = found.map(|k| k + n <= until).unwrap_or(false);
        let end = if in_window { found.unwrap() } else { until };
        let (lo, hi) = trim_hws(origin, i, end, pad_hws);
        if !drop_empty || hi > lo {
            out.push((lo, hi));
        }
        if !in_window {
            i = until + 1;
        } else {
            i = found.unwrap() + n;
        }
    }
    out
}

fn trim_hws(origin: &str, from: usize, until: usize, pad: bool) -> (usize, usize) {
    if !pad {
        return (from, until);
    }
    let bytes = origin.as_bytes();
    let mut lo = from;
    let mut hi = until;
    while lo < hi && is_hspace_byte(bytes[lo]) {
        lo += 1;
    }
    while hi > lo && is_hspace_byte(bytes[hi - 1]) {
        hi -= 1;
    }
    (lo, hi)
}

fn index_of_blank_line(s: &str, from: usize, until: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = from;
    while i + 1 < until {
        if bytes[i] == b'\n' && bytes[i + 1] == b'\n' {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Strongest ladder separator Layer 1 would pick (`"blocks"` / `"line"` / `","` / `"hws"` / `"glued"`).
pub fn choose_separator(input: &str) -> String {
    let owned;
    let origin = if input.as_bytes().contains(&b'\r') {
        owned = super::cursor::normalize_newlines(input);
        owned.as_str()
    } else {
        input
    };
    let core_end = strip_trailing_lfs_end(origin, 0, origin.len());
    choose_window(origin, 0, core_end).key().to_string()
}

/// Debug helper: which ladder separator Layer 1 would pick, and why.
pub fn explain_separator(input: &str) -> String {
    let owned;
    let origin = if input.as_bytes().contains(&b'\r') {
        owned = super::cursor::normalize_newlines(input);
        owned.as_str()
    } else {
        input
    };
    let core_end = strip_trailing_lfs_end(origin, 0, origin.len());
    let core = &origin[..core_end];
    let selected = choose(core);
    let mut present = Vec::new();
    if contains_at(origin, 0, core_end, b'\n', b'\n') {
        present.push(preview("blocks", 16));
    }
    if contains_char(origin, 0, core_end, b'\n') {
        present.push(preview("line", 16));
    }
    if contains_char(origin, 0, core_end, b',') {
        present.push(preview(",", 16));
    }
    if exists_hspace(origin, 0, core_end) {
        present.push(preview("hws", 16));
    }
    format!(
        "selected separator: {}\ncandidates found: [{}]",
        preview(selected.key(), 16),
        present.join(", ")
    )
}

/// Hint attached when a Layer-1 automatic split then fails to parse an element.
pub fn ladder_hint(sep: &SepSpec) -> String {
    format!(
        "separator {} was selected by Layer 1; consider Vec<Vec<_>> / Vec<(_, _)> or explicit sep_by(...)",
        preview(sep.key(), 16)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_named_specs() {
        assert_eq!(parse_spec("hws"), Ok(SepSpec::Hws));
        assert_eq!(
            parse_spec("line"),
            Ok(SepSpec::Newline { drop_empty: true })
        );
        assert_eq!(
            parse_spec("blocks"),
            Ok(SepSpec::Blank { drop_empty: true })
        );
        assert_eq!(parse_spec("glued"), Ok(SepSpec::Glued));
        assert_eq!(parse_spec("comma"), Ok(comma_ladder()));
        assert!(parse_spec("''").is_err());
        assert!(parse_spec("'\\r'").is_err());
        assert_eq!(
            parse_spec(" ").unwrap(),
            SepSpec::Exact {
                value: " ".into(),
                drop_empty: false,
                pad_hws: false
            }
        );
        assert!(parse_spec("nl").is_err());
        assert!(parse_spec("ws").is_err());
        assert!(parse_spec("").is_err());
    }

    #[test]
    fn quoted_spec() {
        let s = parse_spec("', '").unwrap();
        assert_eq!(
            s,
            SepSpec::Exact {
                value: ", ".into(),
                drop_empty: false,
                pad_hws: false
            }
        );
    }

    #[test]
    fn choose_strips_trailing_nl() {
        assert_eq!(choose(strip_trailing_lfs("1,2,3\n")).key(), ",");
        assert_eq!(choose("1\n2\n3").key(), "line");
        assert_eq!(choose("1\n\n2").key(), "blocks");
        assert_eq!(choose("3   4").key(), "hws");
        assert_eq!(choose("^>v<").key(), "glued");
    }

    #[test]
    fn split_comma_keeps_empty() {
        let sep = parse_spec(",").unwrap();
        let r = split_ranges("1,,2", 0, 4, &sep);
        assert_eq!(r, vec![(0, 1), (2, 2), (3, 4)]);
    }

    #[test]
    fn split_multi_char_does_not_cross_window() {
        let sep = SepSpec::Exact {
            value: "->".into(),
            drop_empty: false,
            pad_hws: false,
        };
        let r = split_ranges("ab->cd", 0, 3, &sep);
        assert_eq!(r, vec![(0, 3)]);
    }
}
