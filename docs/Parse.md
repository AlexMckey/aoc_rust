# Parse (`Parse`)

Declarative parser used by `AutoParse`. If `Parsed: Parse`, the solution parses
automatically. For a custom format, `impl SolutionParse`.

Aligned with Scala `mckey_lib.parser.Parse`. Production day parsers assume valid
puzzle input.

```rust
use mckey_lib::prelude::*; // Parse, Word, Line, Digits, Bits, SelfDelimited, …
```

There is no `Parse for String`. Use [`Word`], [`Line`], or [`Rest`].

## Layers

| Layer | How | Role |
|---|---|---|
| **1** | type-driven impls + separator ladder | `Vec<i32>`, `Vec<(i32,i32)>`, … |
| **2** | `#[derive(Parse)]` + `#[format]` | record templates `{field}` / `{field:spec}` |
| **3** | combinators | `sep_by`, `lines`, `blocks`, `glued`, `many`, `opt`, `attempt` |
| **4** | domain impls next to / with the type | `Dir`, `Pos`, `CharGrid` |

Layers 1–2 desugar into Layer 3. Layer 4 is just more `Parse` impls. The runtime
is a zero-copy [`Cursor`] window `[pos, lim)` into a newline-normalized origin.

Rust wrappers `Lines<T>` / `Blocks<T>` / `Sep<T, S>` override the ladder when
the type alone would guess wrong (Scala uses `.lines` / `.blocks` / `.sepBy`).

## Result

```rust
i32::parse("12")                 // Result<i32, ParseError>
Vec::<i32>::parse("12\n14\n1969")
```

A failed parse prints line/column, optional field path, the source line, and a caret.
`ParseError` stores an absolute offset and the source; line, column, and snippet
are computed only when shown. A detached `ParseError::new("…")` has no source
and prints `parse error: …`, not a fake `1:1`. `|` and enum keep the error with
the largest offset; equal offsets merge “expected …” messages into a flat
`expected one of: A | B | C` (nested `one of` is flattened). A semantic error
is not merged into that list. Enum commit follows the farthest cursor a failing
case actually left, which may be a different case than the best diagnostic
offset. `emap` attaches a detached `ParseError::new("…")` to the start of the
consumed token.

```text
parse error at 2:3 (cnt): expected i32
xx blue
  ^
```

`|` at the same offset merges two “expected …” messages. First failure is enough.

Leaves restore the cursor when no token is present. That is enough for
`opt` / `many` / `|`. A token that started and then failed is committed:
alternatives are not tried. Conversion failures after a token is recognized
(`bool` unknown word, integer overflow) are committed — the cursor stays past
the token. Cursor position and commitment are separate: `ParseError.committed`
is the semantic flag; the cursor may still be restored.

`char` is not a restoring leaf: a non-empty window always consumes one
character, so `.opt` / `|` cannot retreat from “the wrong letter”. Empty
input is the only empty failure.

`.sep_by1` / `.lines1` / `.blocks1` restore the mark when the collection is
empty, so they remain empty failures (same commit protocol as `.many1`).

Window-splitting combinators (`sep_by`, `lines`, `blocks`, Layer 1 lists)
split the whole window first, then parse independent ranges. If any element
fails, the outer cursor is restored to the start of the collection, but the
error is **committed** — the collection started. `|` / `.opt` will not treat
a malformed collection as absence. Wrap with `.attempt` to restore empty
failure. `.cut` marks any failure committed.

Enum **derivation** is not public `|`: each case is tried from the same mark
(full rewind), so overlapping prefixes (`move 5` vs `move from 1 to 2`) work.

Optional fields are not in `#[format]`. Use Layer-3 `.opt()` / `Parser::opt`
when you need an optional parser. `attempt` / `cut` are Layer 3 only.

## Newlines

Every parse path runs `normalize_newlines` once (`\r\n` / `\r` → `\n`).
The same conversion is applied to `#[format]` templates at compile time.

Trailing newlines of a fragment are terminators, not empty elements — they are
stripped before the ladder and before splitting a field window.

`parse` allows leftover trailing newlines. `parse_exact` allows nothing leftover.

## Whitespace

Leaves **do not** skip leading whitespace. Spacing in a template is exact.

| Token | Meaning |
|---|---|
| a space in the template | one required horizontal space |
| `~` | optional horizontal space (space / tab, not newline) |
| `~~` | literal `~` |
| a pure-whitespace literal (`\n`, two spaces, …) | exact match of those characters |
| `:hws` | collection split on a run of spaces / tabs |
| `:line` | newline separator, empty lines dropped |
| `:blocks` | blank-line separator, empty blocks dropped |
| `:glued` | no separator; repeat the element (newlines between items are skipped) |
| `:comma` | comma-separated chunks with optional spaces/tabs around every chunk, including the start and end of the collection |
| `,` `;` `->` … | exact separator; empty chunks are kept |
| `{xs:', '}` `{xs:", "}` `{xs:'\n'}` `{xs:'}'}` | quoted exact separator (`'` or `"`; spaces preserved; `\n` `\t` `\\`; `\r` is rejected; `{` / `}` must be quoted) |

There is no `~+`. Write a required space, and `~` after it if extra spaces may
follow (`" ~"`). Do not use `:nl`, `:ws`, `:lines`, or `:blank`. Named specs are
`:hws`, `:line`, `:blocks`, `:glued`, `:comma`. `:blocks` is a **run** of two
or more LFs; extra blank lines are the separator, not empty elements.
To keep empty lines or empty blocks, use an exact / quoted separator
(`{rows:'\n'}`, `{items:'\n\n'}`).

### Leaf parsers

| Parser | Leading skip | Notes |
|---|---|---|
| `i32`, `i64`, `f64`, `Digits`, `Bits` | none | Self-delimited. Optional `+`/`-` on numbers (`+123`). Overflow is a committed failure. An incomplete float exponent (`1e`, `1e+`) is not consumed. |
| `bool` | none | `true` / `false` as a whole word (ignore-case). **Not** self-delimited — `{flag},{n}` isolates to the comma. Unknown word is a committed failure. |
| `Word` | none | Reads until the first whitespace |
| `char` | none | One any character; no rollback on a non-empty window |
| `Dir` | none | Current character only; unknown char is an empty failure |
| `Line` | none | Current physical line, terminator consumed. An empty window is `""`, not an error. |
| `Rest`, `CharGrid` | none | Remaining window, untrimmed |
| `()` / `~` | optional horizontal space | Always succeeds. `Parse for ()` is Rust sugar for `~`, not part of the template language. |
| Template literal | none | Exact, including whitespace as written |

### `#[format]` field windows

A collection **field** in a mixed `#[format]` must have an explicit `:spec` —
the Layer-1 ladder is not used to guess that field's separator. The **element**
type may still be Layer 1: `{updates:line}` as `Vec<Vec<i32>>` splits
lines explicitly, then each line is `Vec<i32>` (comma vs hws).

A single-field struct whose only field is a collection may omit `#[format]` —
that is Layer 1 on the whole fragment.

Bounded leaves parse in place. They are **not** sliced to the next literal
(`{from}-{to}` is `i32`, then `-`, then `i32`). A type is bounded when it is
[`SelfDelimited`] — numeric leaves, `char`, `Digits`, `Bits`, `Dir`, `Pos`.
`bool`, `Word`, derived word-matching enums, and wrappers over `Word` isolate
to the next literal (`{flag},{n}`, `{color},{n}`). Custom leaves that truly
stop on their own opt in with `#[delimited]` on the field.

Unbounded text (`Word`, `Rest`, `Line`, `bool`, `CharGrid`) and collection
fields still run until the next **non-empty** literal (`{parent}){child}`,
`{maze}\n\n{path:glued}`). The next template item after an unbounded field must
be that literal. `~` or another field is not a boundary (`{text}~:{n}` and
`{left}{right}` for two `Word`s are compile errors).

`:hws` splits on spaces/tabs only, not newlines.

## Layer 1 — type-driven

```rust
parse::<Vec<i32>>("12\n14\n1969")
parse::<Vec<i32>>("1,9,10,3")
parse::<Vec<(i32, i32)>>("3   4\n1  2")
parse::<Vec<Dir>>("^>v<")
CharGrid::parse(maze_text)
```

Separator ladder for `Vec<T>` / `HashSet<T>`:

```text
blocks  ≻  line  ≻  ","  ≻  hws  ≻  glued
```

A trailing newline is ignored when choosing the separator, so `"1,2,3\n"` stays
comma-separated. The comma step trims optional spaces/tabs around each comma, so
`"1, 2, 3"` and `"  1,2,3  "` still work at Layer 1. Inside `#[format]`,
`{vals:,}` is strict — write `{vals:comma}` for the same padded CSV as Layer 1,
or `{vals:', '}` when the comma must be followed by exactly one space.

Packed input with no whitespace (`^>v<`) falls through to `glued`. Leftover
non-element characters after a glued Layer-1 list are an error (`"^>v<x"`).

`explain_separator(input)` prints the selected separator and which ladder
candidates appear in the fragment. If an element fails after an automatic
choice, the error names the separator and hints at `Vec<Vec<_>>` / `Vec<(_, _)>`
/ `.sep_by`.

Use **Layer 1** when the whole file is one homogeneous collection.
Use **`#[format]`** as soon as the line has mixed literals or more than one collection.
Use **combinators** when you want a fixed separator and no guessing.

## Layer 2 — `#[format]` + `#[derive(Parse)]`

```rust
#[derive(Parse)]
#[format("{from}-{to}")]
struct IdRange { from: i64, to: i64 }
```

| Token | Meaning |
|------|---------|
| `{name}` | field; a collection needs `:spec` |
| `{name:spec}` | collection field with [`SepSpec`] |
| `~` | optional horizontal whitespace |
| `~~` | literal `~` |
| `{{` / `}}` | literal braces |

A field name may appear once. Products with more than one field need `#[format]`.
A single-field struct may omit it (`{name}` is implied).

### Multiline templates

```rust
#[derive(Parse)]
#[format(margin = true, "
  |Button A: X+{ax}, Y+{ay}
  |Button B: X+{bx}, Y+{by}
  |Prize: X={px}, Y={py}
")]
struct Machine { … }
```

Rules, applied at compile time:

1. `\r\n` / `\r` in the template become `\n`.
2. `strip_margin` runs only when `#[format(margin = true, "…")]`. At least one
   line must then have optional whitespace followed by `|`. Without `margin`,
   a leading `|` is a literal character of the template.
3. One leading newline and one trailing newline of the template are stripped.
4. Every remaining character is significant, including spaces.

### Separator spec

| Spec | Meaning | Empty chunks |
|---|---|---|
| `,` `;` `->` … | exact string | keep (`"1,,2"` is an error) |
| quoted `', '` `' -> '` `'\n'` | exact string, spaces kept | keep |
| `hws` | run of spaces / tabs | drop |
| `line` | newline, skip empty lines | drop |
| `blocks` | blank line, skip empty blocks | drop |
| `comma` | `,` with optional hws padding (same as Layer 1) | keep |
| `glued` | `many` of the element; skip newlines between items | n/a |

`{field:}` (empty spec) is a compile error — write `:glued` for no separator.

```rust
#[derive(Parse)]
#[format("{dir}{count}")]
struct Segment { dir: Dir, count: i32 }

#[derive(Parse)]
#[format("{maze}\n\n{path:glued}")]
struct Input { maze: CharGrid, path: Vec<Dir> }
```

`R8` is two glued scalar fields, not `:glued`. `:glued` is a collection of
one element type (`^>v<`, possibly wrapped across lines).

## Enums

`#[derive(Parse)]` on an enum tries each case in declaration order from the same
cursor mark (full rewind). The public error is the farthest diagnostic (merge
by offset); the cursor is left at the farthest **consumption**, which may belong
to a different case. A committed collection inside a case stays committed for
public `|` — wrap the enum parser with `.attempt` to make it empty.

1. **Declaration order = try order.** Put the more specific case first.
   All-literal singleton templates that prefix a later case produce a compile
   warning (`don't()` before `do()` is the right order).
2. **Unit without `#[format]`** — exact case-insensitive match of the variant name.
   First-letter shortcuts (`"N"` → `North`) are not used.
3. **Unit with `#[format]`** — the template is a literal (fields are a compile
   error) and must consume at least one character (`#[format("")]` / `~` alone
   are errors). Zero-field product variants (`Ping()`) are rejected.

A product case needs `#[format]`.

```rust
#[derive(Parse)]
enum Color { Red, Green, Blue }          // "red" / "Red" / "RED" — not "R"

#[derive(Parse)]
enum Cmd {
    #[format("toggle x={x}, y={y}")]
    Toggle { x: i32, y: i32 },
    #[format("don't()")]
    Disable,
    #[format("do()")]
    Enable,
}
```

## Layer 3 — combinators

Everyday combinators: `sep_by` / `sep_by1` / `lines` / `lines1` / `blocks` /
`blocks1` / `glued` / `words` / `csv` / `.opt` / `.or` / `.attempt` / `.cut`,
plus `ints`, `longs`, `extract`, `regex`, `from` / `whole` / `total`,
`validate` / `emap` / `flat_map` / `zip` / `between`. `many` is the
strict repeater (no skip between items); packed directions with line wraps use
`:glued` / `.glued()`, not `i32.many`.

```rust
Parser::<i32>::of().sep_by(", ").parse("1, 2, 3")
Parser::<i32>::of().sep_by("hws").parse("1  2")
Parser::<i32>::of().csv().parse("1, 2, 3")
extract::<i32>(&Regex::new(r"-?\d+").unwrap()).parse("x=-3 y=10")
list.attempt().or(other)   // malformed CSV is empty, so `other` runs
```

`.attempt` restores the cursor and reports an empty failure. `.cut` marks any
failure committed (`|` / `.opt` will not retry). `regex(pattern, expected)` is
`looking_at` at the current position (not a search — that is `extract`). A
zero-width match is an error. `validate` / `emap` attach a detached error to
the start of the consumed token.

`total` is the escape hatch for a true whole-fragment function.

`.opt` is Layer 3 only. There is no `Parse for Option<T>`.

## Layer 4 — domain types

- `Parse for Dir` — one character `N/U/^`, `S/D/v`, `E/R/>`, `W/L/<` at the current
  position (no leading skip). [`SelfDelimited`], so `"{dir}{count}"` is `R8`.
  Put the space in the template when needed: `"{dir} {dist}"`.
- `Parse for Pos` — `"3,4"`, `"3 4"`, `"3;4"`, `"(3,4)"`. [`SelfDelimited`].
- `Parse for CharGrid` — remaining window as a rectangle; ragged rows are a `ParseError`.
  Not self-delimited.

## Tokens

| Type | Meaning |
|------|---------|
| `bool` | `true`/`false` (case-insensitive whole word). Unknown word is committed. |
| `Word` | `\S+` from the current character |
| `Line` | one physical line, interior spaces kept |
| `Rest` | remaining fragment |
| `Digits` | `"987"` → `Vec<u8>` `{9,8,7}` |
| `Bits` | `.#` / `10` → `Vec<bool>` |

## Custom parse in a day solution

Prefer `#[format]` + `#[derive(Parse)]`. `Dir` consumes one character, so glued
tokens like `R8` do not need a custom `SolutionParse`.
