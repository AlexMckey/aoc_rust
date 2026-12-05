//! Layer 2 format tests — aligned with Scala `AocParseLayer1Test`.

use super::*;
use crate::geometry::Dir;
use crate::grid::CharGrid;

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{cnt} {color}")]
struct Cube {
    cnt: i32,
    color: Word,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{cubes:', '}")]
struct Round {
    cubes: Vec<Cube>,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("Game {id}: {rounds:'; '}")]
struct Game {
    id: i32,
    rounds: Vec<Round>,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{center}){sat}")]
struct Orbit {
    center: Word,
    sat: Word,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{from}-{to}")]
struct Range {
    from: i32,
    to: i32,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("Card ~{id}: {win:hws} | {you:hws}")]
struct Card {
    id: i32,
    win: Vec<i32>,
    you: Vec<i32>,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{vals:,}")]
struct Csv {
    vals: Vec<i32>,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{from}-to-{to} map:")]
struct MapHeader {
    from: Word,
    to: Word,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{{{inner}}}")]
struct Braced {
    inner: i32,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("A: {a}\nB: {b}")]
struct Rec {
    a: i32,
    b: i32,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{items:blocks}")]
struct Recs {
    items: Vec<Rec>,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{maze}\n\n{path:glued}")]
struct DirPath {
    maze: Word,
    path: Vec<Dir>,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{rows:\n}")]
struct Sheet {
    rows: Vec<Line>,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{dir}{count}")]
struct Seg {
    dir: Dir,
    count: i32,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{dir} {dist}")]
struct Spaced {
    dir: Dir,
    dist: i32,
}

#[derive(Debug, PartialEq, Eq, Parse)]
struct Wrap {
    n: i32,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{vals:', '}")]
struct QuotedCsv {
    vals: Vec<i32>,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("x~~{n}")]
struct Tilde {
    n: i32,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{xs:hws}")]
struct Xs {
    xs: Vec<i32>,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("maze:\n\n{maze}")]
struct Maze {
    maze: CharGrid,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{ranges:line}\n\n{ids:line}")]
struct TwoSection {
    ranges: Vec<Range>,
    ids: Vec<i64>,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{path:glued}")]
struct Moves {
    path: Vec<Dir>,
}

#[test]
fn cube_round_game() {
    assert_eq!(
        Cube::parse("3 blue").unwrap(),
        Cube {
            cnt: 3,
            color: Word("blue".into()),
        }
    );

    assert_eq!(
        Round::parse("1 red, 2 green, 3 blue").unwrap(),
        Round {
            cubes: vec![
                Cube {
                    cnt: 1,
                    color: Word("red".into()),
                },
                Cube {
                    cnt: 2,
                    color: Word("green".into()),
                },
                Cube {
                    cnt: 3,
                    color: Word("blue".into()),
                },
            ],
        }
    );

    let g = Game::parse("Game 1: 3 blue, 4 red; 1 red, 2 green, 6 blue").unwrap();
    assert_eq!(g.id, 1);
    assert_eq!(g.rounds.len(), 2);
    assert_eq!(
        g.rounds[0]
            .cubes
            .iter()
            .map(|c| c.color.as_str())
            .collect::<Vec<_>>(),
        vec!["blue", "red"]
    );
}

#[test]
fn orbit_without_regex() {
    assert_eq!(
        Orbit::parse("COM)B").unwrap(),
        Orbit {
            center: Word("COM".into()),
            sat: Word("B".into()),
        }
    );
}

#[test]
fn range_hyphen() {
    assert_eq!(Range::parse("10-25").unwrap(), Range { from: 10, to: 25 });
}

#[test]
fn card_tilde_and_two_lists() {
    let c = Card::parse("Card  1: 41 48 83 86 17 | 83 86  6 31 17  9 48 53").unwrap();
    assert_eq!(c.id, 1);
    assert_eq!(c.win, vec![41, 48, 83, 86, 17]);
    assert_eq!(c.you, vec![83, 86, 6, 31, 17, 9, 48, 53]);
}

#[test]
fn csv_field() {
    assert_eq!(
        Csv::parse("1,2,3").unwrap(),
        Csv {
            vals: vec![1, 2, 3]
        }
    );
    assert!(Csv::parse("1,,3").is_err());
}

#[test]
fn map_header_embedded_literals() {
    assert_eq!(
        MapHeader::parse("seed-to-soil map:").unwrap(),
        MapHeader {
            from: Word("seed".into()),
            to: Word("soil".into()),
        }
    );
}

#[test]
fn literal_braces() {
    assert_eq!(Braced::parse("{42}").unwrap(), Braced { inner: 42 });
}

#[test]
fn lines_over_layer1() {
    let input = "Game 1: 3 blue, 4 red; 1 red, 2 green\nGame 2: 1 blue, 2 green";
    let games: Vec<Game> = parse(input);
    assert_eq!(games.iter().map(|g| g.id).collect::<Vec<_>>(), vec![1, 2]);
}

#[test]
fn field_error_includes_name() {
    let err = Cube::parse("xx blue").unwrap_err();
    assert!(
        err.path.contains("cnt") || err.to_string().contains("cnt"),
        "{err}"
    );
}

#[test]
fn single_field_without_format() {
    assert_eq!(Wrap::parse("42").unwrap(), Wrap { n: 42 });
}

#[test]
fn blank_line_collection() {
    assert_eq!(
        Recs::parse("A: 1\nB: 2\n\nA: 3\nB: 4").unwrap(),
        Recs {
            items: vec![Rec { a: 1, b: 2 }, Rec { a: 3, b: 4 }],
        }
    );
    assert_eq!(
        Recs::parse("A: 1\nB: 2").unwrap(),
        Recs {
            items: vec![Rec { a: 1, b: 2 }],
        }
    );
}

#[test]
fn blank_line_crlf() {
    assert_eq!(
        Recs::parse("A: 1\r\nB: 2\r\n\r\nA: 3\r\nB: 4").unwrap(),
        Recs {
            items: vec![Rec { a: 1, b: 2 }, Rec { a: 3, b: 4 }],
        }
    );
}

#[test]
fn glued_dirs_skip_newlines() {
    let dirs = DirPath::parse("ab\n\n<v\n>>").unwrap();
    assert_eq!(dirs.path, vec![Dir::W, Dir::S, Dir::E, Dir::E]);
}

#[test]
fn glued_rejects_unknown() {
    let err = Moves::parse("^X>").unwrap_err();
    assert!(err.message.contains("expected direction"), "{err}");
    assert_eq!(err.col(), 2);
}

#[test]
fn rows_newline_keeps_line_trailing_spaces() {
    let sheet = Sheet::parse("12 3\n 4 5\n+  *  ").unwrap();
    assert_eq!(
        sheet.rows.iter().map(|l| l.as_str()).collect::<Vec<_>>(),
        vec!["12 3", " 4 5", "+  *  "]
    );
}

#[test]
fn rows_keep_middle_blank_drop_trailing_nl() {
    let sheet = Sheet::parse("ab\n\ncd\n").unwrap();
    assert_eq!(
        sheet.rows.iter().map(|l| l.as_str()).collect::<Vec<_>>(),
        vec!["ab", "", "cd"]
    );
}

#[test]
fn dir_count_glued_segment() {
    assert_eq!(
        Seg::parse("R8").unwrap(),
        Seg {
            dir: Dir::E,
            count: 8
        }
    );
    assert_eq!(
        Seg::parse("U12").unwrap(),
        Seg {
            dir: Dir::N,
            count: 12
        }
    );
    assert_eq!(
        Spaced::parse("R 4").unwrap(),
        Spaced {
            dir: Dir::E,
            dist: 4
        }
    );
}

#[test]
fn quoted_separator() {
    assert_eq!(
        QuotedCsv::parse("1, 2, 3").unwrap(),
        QuotedCsv {
            vals: vec![1, 2, 3]
        }
    );
}

#[test]
fn named_hws_spec() {
    assert_eq!(Xs::parse("1  2  3").unwrap(), Xs { xs: vec![1, 2, 3] });
}

#[test]
fn literal_tilde() {
    assert_eq!(Tilde::parse("x~7").unwrap(), Tilde { n: 7 });
}

#[test]
fn grid_field_and_ragged() {
    let ok = Maze::parse("maze:\n\n#.#\n..#\n#..").unwrap();
    assert_eq!(
        ok.maze,
        CharGrid::from_lines(["#.#", "..#", "#.."]).unwrap()
    );

    let ragged = Maze::parse("maze:\n\n#.#\n.#\n#..").unwrap_err();
    assert!(ragged.message.contains("ragged"), "{ragged}");
    assert_eq!(ragged.line(), 4);
}

#[test]
fn two_section_explicit_specs() {
    assert_eq!(
        TwoSection::parse("1-2\n3-4\n\n10\n20").unwrap(),
        TwoSection {
            ranges: vec![Range { from: 1, to: 2 }, Range { from: 3, to: 4 }],
            ids: vec![10, 20],
        }
    );
}

#[derive(Debug, PartialEq, Eq, Parse)]
enum Color {
    Red,
    Green,
    Blue,
}

#[derive(Debug, PartialEq, Eq, Parse)]
enum Cmd {
    #[format("toggle x={x}, y={y}")]
    Toggle { x: i32, y: i32 },
    #[format("turn on x={x_start}..{x_end}, y={y_start}..{y_end}")]
    TurnOn {
        x_start: i32,
        x_end: i32,
        y_start: i32,
        y_end: i32,
    },
}

#[derive(Debug, PartialEq, Eq, Parse)]
enum Move {
    #[format("move from {a} to {b}")]
    FromTo { a: i32, b: i32 },
    #[format("move {x}")]
    Step { x: i32 },
}

#[derive(Debug, PartialEq, Eq, Parse)]
enum Ping {
    Ping,
    Pong,
}

#[derive(Debug, PartialEq, Eq, Parse)]
enum Token {
    #[format("mul({x},{y})")]
    Mul { x: i32, y: i32 },
    #[format("don't()")]
    Disable,
    #[format("do()")]
    Enable,
}

#[test]
fn unit_enum_ignore_case_no_initial() {
    assert_eq!(Color::parse("red").unwrap(), Color::Red);
    assert_eq!(Color::parse("GREEN").unwrap(), Color::Green);
    assert!(Color::parse("G").is_err());
    assert_eq!(
        parse::<Vec<Color>>("Red Green Blue"),
        vec![Color::Red, Color::Green, Color::Blue]
    );
}

#[test]
fn product_enum() {
    assert_eq!(
        Cmd::parse("toggle x=10, y=20").unwrap(),
        Cmd::Toggle { x: 10, y: 20 }
    );
    assert_eq!(
        Cmd::parse("turn on x=5..12, y=9..10").unwrap(),
        Cmd::TurnOn {
            x_start: 5,
            x_end: 12,
            y_start: 9,
            y_end: 10,
        }
    );
}

#[test]
fn enum_overlapping_prefixes_rewind() {
    assert_eq!(Move::parse("move 5").unwrap(), Move::Step { x: 5 });
    assert_eq!(
        Move::parse("move from 1 to 2").unwrap(),
        Move::FromTo { a: 1, b: 2 }
    );
}

#[test]
fn zero_field_enum_singleton() {
    assert_eq!(Ping::parse("ping").unwrap(), Ping::Ping);
    assert_eq!(Ping::parse("pong").unwrap(), Ping::Pong);
    assert!(Ping::parse("P").is_err());
}

#[test]
fn enum_singleton_fmt_not_case_name() {
    assert_eq!(Token::parse("mul(2,4)").unwrap(), Token::Mul { x: 2, y: 4 });
    assert_eq!(Token::parse("do()").unwrap(), Token::Enable);
    assert_eq!(Token::parse("don't()").unwrap(), Token::Disable);
    assert!(Token::parse("Enable").is_err());
    use regex::Regex;
    let re = Regex::new(r"mul\(\d{1,3},\d{1,3}\)|do\(\)|don't\(\)").unwrap();
    assert_eq!(
        extract::<Token>(&re)
            .parse("xmul(2,4)%don't()_mul(5,5)do()?mul(8,5)")
            .unwrap(),
        vec![
            Token::Mul { x: 2, y: 4 },
            Token::Disable,
            Token::Mul { x: 5, y: 5 },
            Token::Enable,
            Token::Mul { x: 8, y: 5 },
        ]
    );
}

#[test]
fn parse_dir_one_char() {
    assert_eq!(Dir::parse("R").unwrap(), Dir::E);
    assert_eq!(Dir::parse("^").unwrap(), Dir::N);
    assert!(Dir::parse("NE").is_err());
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{flag},{n}")]
struct BoolEntry {
    flag: bool,
    n: i32,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{color},{n}")]
struct Colored {
    color: Color,
    n: i32,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{vals:comma}")]
struct PaddedCsv {
    vals: Vec<i32>,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format(
    margin = true,
    "
  |X+{x}
"
)]
struct Ax {
    x: i32,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{a}{b}")]
struct AdjInts {
    a: i32,
    b: i32,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{xs:'}'}")]
struct ClosedBrace {
    xs: Vec<i32>,
}

#[derive(Debug, PartialEq, Eq, Parse)]
#[format("{xs:\" , \"}")]
struct DqSep {
    xs: Vec<i32>,
}

#[derive(Debug, PartialEq, Eq, Parse)]
enum Payload {
    #[format("{vals:,}")]
    List { vals: Vec<i32> },
    #[format("none")]
    Empty,
}

#[test]
fn bool_isolates_to_comma() {
    assert_eq!(
        BoolEntry::parse("true,1").unwrap(),
        BoolEntry { flag: true, n: 1 }
    );
    assert_eq!(
        BoolEntry::parse("false,0").unwrap(),
        BoolEntry { flag: false, n: 0 }
    );
}

#[test]
fn enum_isolates_to_comma() {
    assert_eq!(
        Colored::parse("Red,1").unwrap(),
        Colored {
            color: Color::Red,
            n: 1
        }
    );
}

#[test]
fn named_comma_pads() {
    assert_eq!(
        PaddedCsv::parse("  1, 2,3  ").unwrap(),
        PaddedCsv {
            vals: vec![1, 2, 3]
        }
    );
}

#[test]
fn margin_opt_in() {
    assert_eq!(Ax::parse("X+3").unwrap(), Ax { x: 3 });
}

#[test]
fn enum_keeps_furthest_inner_error() {
    let inner = Cmd::parse("toggle x=12, y=oops").unwrap_err();
    assert!(
        inner.message.contains("i32") || inner.message.contains("Int"),
        "{inner}"
    );
    assert!(!inner.message.contains("Toggle |"), "{inner}");
    assert!(inner.path.contains("y"), "{inner}");
    assert!(inner.col() > 1, "{inner}");
    let miss = Cmd::parse("xyz").unwrap_err();
    assert!(miss.message.contains("Toggle"), "{miss}");
    assert_eq!(miss.col(), 1);
}

#[test]
fn adjacent_ints_are_greedy() {
    assert!(AdjInts::parse("12").is_err());
    assert!(AdjInts::parse("1 2").is_err());
}

#[test]
fn quoted_brace_separator() {
    assert_eq!(
        ClosedBrace::parse("1}2}3").unwrap(),
        ClosedBrace { xs: vec![1, 2, 3] }
    );
}

#[test]
fn double_quoted_separator() {
    assert_eq!(
        DqSep::parse("1 , 2 , 3").unwrap(),
        DqSep { xs: vec![1, 2, 3] }
    );
}

#[test]
fn enum_committed_collection_for_public_or() {
    let inner = Payload::parse("1,2,x").unwrap_err();
    assert!(
        inner.message.contains("i32") || inner.message.contains("Int"),
        "{inner}"
    );
    assert_eq!(inner.col(), 5);
    assert!(inner.committed, "{inner}");
    let recovered = Parser::<Payload>::of().or(from(|_| Ok(Payload::Empty)));
    let mut c = Cursor::new("1,2,x");
    assert!(recovered.run(&mut c).is_err());
    assert_eq!(c.absolute_pos(), 0);
    let via_attempt = Parser::<Payload>::of()
        .attempt()
        .or(from(|_| Ok(Payload::Empty)));
    let mut c = Cursor::new("1,2,x");
    assert_eq!(via_attempt.run(&mut c).unwrap(), Payload::Empty);
}

#[test]
fn nested_error_path_skips_dot_before_index() {
    let err = ParseError::new("bad")
        .in_field("value")
        .in_field("[2]")
        .in_field("rows")
        .in_field("[1]")
        .in_field("blocks");
    assert_eq!(err.path, "blocks[1].rows[2].value");
}
