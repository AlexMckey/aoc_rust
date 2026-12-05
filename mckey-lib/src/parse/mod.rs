//! Declarative AoC input parsing.
//!
//! Four user-facing layers; combinators + cursor windows are the only runtime:
//!
//! | Layer | How | Role |
//! |-------|-----|------|
//! | **1** | type-driven + separator ladder | `Vec<i32>`, `Vec<(i32,i32)>`, … |
//! | **2** | `#[derive(Parse)]` + `#[format("…")]` | expands **into Layer 3** |
//! | **3** | [`layer2::Parser`] / combinators | `sep_by`, `lines`, `blocks`, `glued`, `many`, `opt`, `attempt` |
//! | **4** | domain next to the type | `Dir`, `Pos`, `CharGrid` |
//!
//! Format grammar (aligned with Scala):
//!
//! ```text
//! template ::= (literal | field | '~' | '~~')*
//! field    ::= '{' name (':' spec)? '}'
//! spec     ::= 'hws' | 'line' | 'blocks' | 'glued' | 'comma' | quoted | exact
//! ```
//!
//! A collection field in a mixed `#[format]` needs an explicit `:spec`.
//! `{field:}` (empty spec) is an error — write `:glued`.
//! A single-field struct may omit `#[format]`.
//!
//! Leaves do not skip leading whitespace. `~` is optional horizontal space;
//! `~~` is a literal `~`. Spacing in a template is exact.
//! `bool` is `true`/`false` only and is not [`SelfDelimited`].
//! `#[format(margin = true, "…")]` opts into `strip_margin`.
//!
//! **Invariant:** the type says *what* the data is; the format says *how*
//! it is written. After parse you hold ordinary `Vec` / `HashSet` / structs.
//!
//! ```
//! use mckey_lib::parse::{parse, Parse};
//!
//! let pairs: Vec<(i32, i32)> = parse("3   4\n1  2\n");
//! assert_eq!(pairs[0], (3, 4));
//!
//! let row: Vec<i32> = parse("10,20,30");
//! assert_eq!(row, vec![10, 20, 30]);
//! ```
//!
//! ```
//! use mckey_lib::parse::Parse;
//!
//! #[derive(Debug, PartialEq, Eq, Parse)]
//! #[format("{before}|{after}")]
//! struct Rule {
//!     before: i32,
//!     after: i32,
//! }
//!
//! let r = Rule::parse("47|53").unwrap();
//! assert_eq!(r, Rule { before: 47, after: 53 });
//! ```

mod collections;
mod cursor;
mod error;
pub mod layer2;
mod primitives;
mod self_delimited;
mod sep;
mod traits;

pub use collections::{Bits, Blocks, Digits, LineSet, Lines, Sep};
pub use cursor::Cursor;
pub use error::ParseError;
pub use layer2::{Parser, extract, extract_pat, from, ints, longs, regex, total, whole};
pub use primitives::{Line, Rest, Word};
pub use self_delimited::SelfDelimited;
pub use sep::{SepSpec, choose_separator, explain_separator, parse_spec as parse_sep_spec};
pub use traits::{Parse, parse, parse_labeled, parse_window};

/// Re-export derive macro (Layer 2 → expands to [`layer2`]).
pub use mckey_parse_derive::Parse;

/// Deprecated alias: derive used to call `__rt`; now prefer [`layer2`].
#[doc(hidden)]
pub mod __rt {
    pub use super::layer2::*;
}

#[cfg(test)]
mod layer1_tests;
#[cfg(test)]
mod runtime_tests;
