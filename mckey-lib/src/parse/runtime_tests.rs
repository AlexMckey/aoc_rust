//! Layer 1 runtime tests — aligned with Scala `AocParseTest`.

use super::layer2::{Combinator, lit, value_until};
use super::*;
use crate::geometry::{Dir, Pos};

#[test]
fn parse_int_sign_and_trailing() {
    assert_eq!(i32::parse("42").unwrap(), 42);
    assert_eq!(i32::parse("42\n").unwrap(), 42);
    assert_eq!(i32::parse_exact("42").unwrap(), 42);
    assert!(i32::parse_exact("42\n").is_err());
    assert!(i32::parse(" 42").is_err());
    assert_eq!(i32::parse("-7").unwrap(), -7);
    assert!(i32::parse("x").is_err());
    assert_eq!(i64::parse("1234567890123").unwrap(), 1234567890123);
}

#[test]
fn word_rest_line_digits_bits() {
    assert_eq!(Word::parse("COM").unwrap().as_str(), "COM");
    assert_eq!(
        Rest::parse(" anything here ").unwrap().as_str(),
        " anything here "
    );
    assert_eq!(
        Line::parse(" 45 64  387 23").unwrap().as_str(),
        " 45 64  387 23"
    );
    let lines: Vec<Line> = parse("a b\nc d");
    assert_eq!(
        lines.iter().map(|l| l.as_str()).collect::<Vec<_>>(),
        vec!["a b", "c d"]
    );
    assert_eq!(Digits::parse("987654").unwrap().0, vec![9, 8, 7, 6, 5, 4]);
    assert_eq!(
        Bits::parse(".##.").unwrap().0,
        vec![false, true, true, false]
    );
}

#[test]
fn extract_pulls_every_match() {
    use regex::Regex;
    let re = Regex::new(r"mul\(\d+,\d+\)").unwrap();
    let muls = extract::<Rest>(&re).parse("xmul(2,4)%mul(3,7)!").unwrap();
    assert_eq!(
        muls.iter().map(|r| r.as_str()).collect::<Vec<_>>(),
        vec!["mul(2,4)", "mul(3,7)"]
    );
    assert_eq!(ints().parse("x=-3 y=10").unwrap(), vec![-3, 10]);
}

#[test]
fn boolean_is_whole_token() {
    assert_eq!(bool::parse("true").unwrap(), true);
    assert_eq!(bool::parse("false").unwrap(), false);
    assert_eq!(bool::parse("FALSE").unwrap(), false);
    assert_eq!(bool::parse("True").unwrap(), true);
    assert!(bool::parse("1").is_err());
    assert!(bool::parse("yes").is_err());
    assert!(bool::parse("ON").is_err());
    assert!(bool::parse("disabled").is_err());
    assert!(bool::parse("10").is_err());
    assert!(bool::parse("trueish").is_err());
    assert!(bool::parse("2").is_err());
}

#[test]
fn list_int_ladder() {
    assert_eq!(parse::<Vec<i32>>("12\n14\n1969"), vec![12, 14, 1969]);
    assert_eq!(choose_separator("12\n14"), "line");
    assert_eq!(
        parse::<Vec<i32>>("1,9,10,3,2,3,11,0"),
        vec![1, 9, 10, 3, 2, 3, 11, 0]
    );
    assert_eq!(choose_separator("1,2,3"), ",");
    assert_eq!(choose_separator("1, 2, 3"), ",");
    assert_eq!(parse::<Vec<i32>>("1, 2, 3"), vec![1, 2, 3]);
    assert_eq!(parse::<Vec<i32>>("10 20 30"), vec![10, 20, 30]);
    assert_eq!(choose_separator("10 20 30"), "hws");
}

#[test]
fn trailing_newline_does_not_promote() {
    assert_eq!(choose_separator("1,2,3\n"), ",");
    assert_eq!(parse::<Vec<i32>>("1,2,3\n"), vec![1, 2, 3]);
    assert_eq!(choose_separator("10 20 30\n"), "hws");
    assert_eq!(parse::<Vec<i32>>("10 20 30\n"), vec![10, 20, 30]);
    assert_eq!(parse::<Vec<i32>>("1\n2\n3\n"), vec![1, 2, 3]);
    assert_eq!(choose_separator("1\n2\n3\n\n"), "line");
    assert_eq!(parse::<Vec<i32>>("1\n2\n3\n\n"), vec![1, 2, 3]);
}

#[test]
fn nested_and_pairs() {
    assert_eq!(
        parse::<Vec<(i32, i32)>>("3   4\n1  2\n"),
        vec![(3, 4), (1, 2)]
    );
    assert_eq!(
        parse::<Vec<Vec<i32>>>("1 2 3\n4 5 6"),
        vec![vec![1, 2, 3], vec![4, 5, 6]]
    );
    let banks: Vec<Digits> = parse("987\n654");
    assert_eq!(
        banks.iter().map(|d| d.0.clone()).collect::<Vec<_>>(),
        vec![vec![9, 8, 7], vec![6, 5, 4]]
    );
}

#[test]
fn sep_by_strict() {
    let p = Parser::<i32>::of().sep_by(",");
    assert_eq!(p.parse("10,20,30").unwrap(), vec![10, 20, 30]);
    assert!(Parser::<i32>::of().sep_by(",").parse("1,,2").is_err());
    assert_eq!(
        Parser::<i32>::of()
            .sep_by_drop(",", Some(true))
            .parse("1,,2")
            .unwrap(),
        vec![1, 2]
    );
    assert_eq!(
        Parser::<i32>::of()
            .sep_by("hws")
            .parse("41  48  83")
            .unwrap(),
        vec![41, 48, 83]
    );
    assert!(Parser::<i32>::of().sep_by(";").parse("1\n2").is_err());
    assert_eq!(
        Parser::<i32>::of().sep_by(";").parse("1;2").unwrap(),
        vec![1, 2]
    );
}

#[test]
fn double_stops_at_delimiter() {
    assert_eq!(
        Parser::<f64>::of().sep_by(",").parse("3.14,2").unwrap(),
        vec![3.14, 2.0]
    );
    assert_eq!(f64::parse("-2.5e1").unwrap(), -25.0);
}

#[test]
fn leftover_space_not_skipped() {
    assert!(Parser::<i32>::of().opt().parse("").unwrap().is_none());
    assert_eq!(Parser::<i32>::of().opt().parse("42").unwrap(), Some(42));
    assert!(i32::parse(" 42").is_err());
}

#[test]
fn layer1_wrong_nesting_names_separator() {
    let err = Vec::<i32>::parse("1 2\n3 4").unwrap_err();
    assert!(err.message.contains("separator"), "{err}");
    assert!(err.message.contains("Layer 1"), "{err}");
}

#[test]
fn explain_separator_reports_choice() {
    let text = explain_separator("1,2,3\n");
    assert!(text.contains("\",\""), "{text}");
}

#[test]
fn sep_by_error_path_index() {
    let err = Parser::<i32>::of().sep_by(",").parse("1,2,x").unwrap_err();
    assert!(err.path.contains("[2]"), "{err}");
    assert_eq!(err.col(), 5);
}

#[test]
fn parse_error_shows_caret() {
    let err = i32::parse("x").unwrap_err();
    let s = err.to_string();
    assert!(s.contains("expected i32") || s.contains("expected"), "{s}");
    assert!(s.contains('^'), "{s}");
}

#[test]
fn glued_and_packed_dirs() {
    assert_eq!(
        Parser::<Dir>::of().glued().parse("^>v<\n^").unwrap(),
        vec![Dir::N, Dir::E, Dir::S, Dir::W, Dir::N]
    );
    assert_eq!(
        parse::<Vec<Dir>>("^>v<"),
        vec![Dir::N, Dir::E, Dir::S, Dir::W]
    );
    assert!(Vec::<Dir>::parse("^>v<x").is_err());
}

#[test]
fn pos_formats() {
    assert_eq!(Pos::parse("3,4").unwrap(), Pos::new(3, 4));
    assert_eq!(Pos::parse("3 4").unwrap(), Pos::new(3, 4));
    assert_eq!(Pos::parse("3;4").unwrap(), Pos::new(3, 4));
    assert_eq!(Pos::parse("(3,4)").unwrap(), Pos::new(3, 4));
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{a:,}\n{b:,}")]
struct PairWires {
    a: Vec<i32>,
    b: Vec<i32>,
}

#[test]
fn two_comma_lists_split_by_newline() {
    assert_eq!(
        PairWires::parse("1,2,3\n4,5").unwrap(),
        PairWires {
            a: vec![1, 2, 3],
            b: vec![4, 5],
        }
    );
}

#[test]
fn plus_sign_int() {
    assert_eq!(i32::parse("+7").unwrap(), 7);
}

#[test]
fn hashset_drops_duplicates() {
    use std::collections::HashSet;
    let s: HashSet<i32> = parse("1,2,1");
    assert_eq!(s, HashSet::from([1, 2]));
}

#[test]
fn layer1_comma_trims_outer_padding() {
    assert_eq!(parse::<Vec<i32>>("  1,2,3  "), vec![1, 2, 3]);
}

#[test]
fn malformed_collection_is_committed() {
    let list = Parser::<i32>::of().sep_by(",");
    let mut c = Cursor::new("1,x");
    assert!(list.run(&mut c).is_err());
    assert_eq!(c.absolute_pos(), 0);
    assert!(list.clone().opt().parse("1,x").is_err());
    let recovered = list.clone().or(from(|_| Ok(vec![0])));
    assert!(recovered.parse("1,x").is_err());
    let mut c = Cursor::new("1,x");
    assert_eq!(list.clone().attempt().opt().run(&mut c).unwrap(), None);
    let mut c = Cursor::new("1,x");
    assert_eq!(
        list.clone()
            .attempt()
            .or(from(|_| Ok(vec![0])))
            .run(&mut c)
            .unwrap(),
        vec![0]
    );
    let overflow = "1,2147483648";
    assert!(list.clone().opt().parse(overflow).is_err());
    let mut c = Cursor::new(overflow);
    assert_eq!(list.attempt().opt().run(&mut c).unwrap(), None);
}

#[test]
fn cut_makes_empty_failure_committed() {
    let foo = from(|c| lit("foo").run(c));
    let bar = from(|c| lit("bar").run(c));
    assert!(foo.clone().cut().or(bar.clone()).parse("bar").is_err());
    assert!(foo.or(bar).parse("bar").is_ok());
}

#[test]
fn bool_unknown_is_committed() {
    assert!(Parser::<bool>::of().opt().parse("truth").is_err());
    assert!(
        Parser::<bool>::of()
            .or(from(|_| Ok(false)))
            .parse("truth")
            .is_err()
    );
    assert_eq!(Parser::<bool>::of().opt().parse("").unwrap(), None);
}

#[test]
fn int_overflow_is_committed() {
    let overflow = "2147483648";
    assert!(i32::parse(overflow).is_err());
    assert!(Parser::<i32>::of().opt().parse(overflow).is_err());
    assert!(
        Parser::<i32>::of()
            .or(Parser::<Word>::of().map(|_| 0))
            .parse(overflow)
            .is_err()
    );
    assert!(
        Parser::<i64>::of()
            .opt()
            .parse("9223372036854775808")
            .is_err()
    );
}

#[test]
fn quoted_separator_escapes() {
    assert_eq!(
        parse_sep_spec("'\\n'").unwrap(),
        SepSpec::Exact {
            value: "\n".into(),
            drop_empty: false,
            pad_hws: false
        }
    );
    assert_eq!(
        parse_sep_spec("'\\t'").unwrap(),
        SepSpec::Exact {
            value: "\t".into(),
            drop_empty: false,
            pad_hws: false
        }
    );
    assert_eq!(
        parse_sep_spec("'\\\\'").unwrap(),
        SepSpec::Exact {
            value: "\\".into(),
            drop_empty: false,
            pad_hws: false
        }
    );
    assert!(parse_sep_spec("'\\x'").is_err());
    assert!(parse_sep_spec("'\\r'").is_err());
    assert!(parse_sep_spec("''").is_err());
    assert!(parse_sep_spec("\"\"").is_err());
    assert!(Parser::<i32>::of().sep_by("''").parse("123").is_err());
}

#[test]
fn named_comma_spec() {
    assert_eq!(
        Parser::<i32>::of()
            .sep_by("comma")
            .parse("  1, 2,3  ")
            .unwrap(),
        vec![1, 2, 3]
    );
    assert_eq!(Parser::<i32>::of().csv().parse("1, 2").unwrap(), vec![1, 2]);
    assert_eq!(
        Parser::<i32>::of().words().parse("1  2").unwrap(),
        vec![1, 2]
    );
}

#[test]
fn sep_by1_empty_is_empty_failure() {
    let one = Parser::<i32>::of().sep_by1(",").or(from(|_| Ok(vec![0])));
    assert_eq!(one.parse("").unwrap(), vec![0]);
    let lines = Parser::<i32>::of().lines1().or(from(|_| Ok(vec![-1])));
    assert_eq!(lines.parse("").unwrap(), vec![-1]);
    let blocks = Parser::<i32>::of().blocks1().or(from(|_| Ok(vec![-2])));
    assert_eq!(blocks.parse("").unwrap(), vec![-2]);
    assert_eq!(
        Parser::<i32>::of().sep_by1(",").parse("1,2").unwrap(),
        vec![1, 2]
    );
}

#[test]
fn char_always_consumes() {
    assert_eq!(Parser::<char>::of().opt().parse("").unwrap(), None);
    assert_eq!(Parser::<char>::of().opt().parse("x").unwrap(), Some('x'));
    let only_a = from(|c| {
        let ch = char::parse_from(c)?;
        if ch == 'a' {
            Ok(ch)
        } else {
            Err(c.error(format!("expected 'a', got '{ch}'")))
        }
    });
    assert!(only_a.clone().opt().parse("b").is_err());
    assert_eq!(only_a.opt().parse("").unwrap(), None);
}

#[test]
fn empty_line_window() {
    assert_eq!(Line::parse("").unwrap().as_str(), "");
    assert_eq!(Line::parse("\n").unwrap().as_str(), "");
    assert_eq!(
        Parser::<Line>::of()
            .sep_by("\n")
            .parse("a\n\nb")
            .unwrap()
            .iter()
            .map(|l| l.as_str())
            .collect::<Vec<_>>(),
        vec!["a", "", "b"]
    );
}

#[test]
fn validate_attaches_to_token_start() {
    let positive = Parser::<i32>::of().validate(|n| {
        if n > 0 {
            Ok(n)
        } else {
            Err("must be positive".into())
        }
    });
    let err = positive.parse("-4").unwrap_err();
    assert_eq!(err.message, "must be positive");
    assert_eq!(err.col(), 1);
    assert!(err.source.is_some());
}

#[test]
fn regex_looking_at() {
    use regex::Regex;
    let re = Regex::new(r"[LR]\d+").unwrap();
    let turn = regex(&re, "turn").validate(|s: String| {
        let n: i32 = s[1..].parse().map_err(|_| "invalid turn".to_string())?;
        Ok(if s.starts_with('L') { -n } else { n })
    });
    assert_eq!(turn.parse("L12").unwrap(), -12);
    assert_eq!(turn.parse("R4").unwrap(), 4);
    let as_re = Regex::new("a*").unwrap();
    let err = regex(&as_re, "as").parse("bbb").unwrap_err();
    assert!(err.message.contains("empty string"), "{err}");
}

#[test]
fn extract_rejects_zero_width() {
    use regex::Regex;
    let re = Regex::new(r"\d*").unwrap();
    let err = extract::<i32>(&re).parse("a1").unwrap_err();
    assert!(err.message.contains("empty string"), "{err}");
    assert_eq!(err.col(), 1);
    let mut c = Cursor::new("a1");
    assert!(extract::<i32>(&re).run(&mut c).is_err());
    assert_eq!(c.absolute_pos(), 0);
}

#[test]
fn value_until_consumes_stop_on_failure() {
    let mut c = Cursor::new("xx|rest");
    assert!(value_until::<i32>("|").run(&mut c).is_err());
    assert_eq!(c.absolute_pos(), 3);
    assert_eq!(c.rest(), "rest");
}

#[test]
fn emap_positions_detached_error() {
    use regex::Regex;
    let re = Regex::new(r"\d+").unwrap();
    let parser: Parser<()> =
        regex(&re, "number").emap(|_: String| Err(ParseError::new("semantic failure")));
    let mut c = Cursor::new("xx42yy");
    c.advance(2);
    let err = parser.run(&mut c).unwrap_err();
    assert_eq!(err.offset, 2);
    assert_eq!(err.col(), 3);
    assert_eq!(c.absolute_pos(), 4);
    let kept: Parser<()> = regex(&re, "number")
        .emap(|_: String| Err(ParseError::at("explicitly-positioned", 9, "explicit")));
    let explicit = kept.parse("42").unwrap_err();
    assert_eq!(explicit.source.as_deref(), Some("explicitly-positioned"));
    assert_eq!(explicit.offset, 9);
}

#[test]
fn either_flattens_and_drops_path() {
    let a: Parser<i32> = from(|c| Err(c.error("expected A")));
    let b: Parser<i32> = from(|c| Err(c.error("expected B")));
    let c: Parser<i32> = from(|c| Err(c.error("expected C")));
    let err = a.or(b).or(c).parse("x").unwrap_err();
    assert_eq!(err.message, "expected one of: A | B | C");
    assert!(!err.message.contains("one of: one of:"));

    let expected: Parser<i32> = from(|c| Err(c.error("expected identifier")));
    let semantic: Parser<i32> = from(|c| Err(c.error("invalid Int: 999999999999")));
    let err = expected.or(semantic).parse("x").unwrap_err();
    assert_eq!(err.message, "invalid Int: 999999999999");

    let left: Parser<()> = from(|c| lit("foo").run(c).map_err(|e| e.in_field("a")));
    let right: Parser<()> = from(|c| lit("bar").run(c).map_err(|e| e.in_field("b")));
    let err = left.or(right).parse("x").unwrap_err();
    assert!(err.path.is_empty(), "{}", err.path);
}

#[test]
fn combinators_zip_between_flat_map() {
    let int = Parser::<i32>::of();
    let comma = from(|c| lit(",").run(c));
    let pair = int.clone().keep_then(comma.clone()).zip(int.clone());
    assert_eq!(pair.parse("3,4").unwrap(), (3, 4));
    assert_eq!(
        int.clone()
            .between(from(|c| lit("(").run(c)), from(|c| lit(")").run(c)))
            .parse("(8)")
            .unwrap(),
        8
    );
    let twice = int.flat_map(|n| {
        from(move |c| {
            lit(",").run(c)?;
            let m = i32::parse_from(c)?;
            Ok((n, m))
        })
    });
    assert_eq!(twice.parse("2,9").unwrap(), (2, 9));
}

#[test]
fn detached_error_display() {
    assert_eq!(
        ParseError::new("bad value").to_string(),
        "parse error: bad value"
    );
    assert_eq!(
        ParseError::new("bad value").in_field("n").to_string(),
        "parse error (n): bad value"
    );
}

#[test]
fn empty_typed_separator_rejected() {
    let err = Parser::<i32>::of()
        .sep_by_sep(SepSpec::Exact {
            value: String::new(),
            drop_empty: false,
            pad_hws: false,
        })
        .parse("123")
        .unwrap_err();
    assert!(err.message.contains("empty separator"), "{err}");
}
