# AGENTS.md

## Цель проекта

Rust-workspace для решения задач [Advent of Code](https://adventofcode.com).

Wishlist / backlog (все модули): [`FUTURE.md`](FUTURE.md) — **только** в корне репо.

Цели:

- быстро писать и запускать решения отдельных дней;
- развивать переиспользуемую библиотеку `mckey-lib` (парсеры, runner, геометрия, поиск);
- держать низкую церемонию: читаемые day-файлы, предсказуемый runner.

## Стек

- Rust 1.97+ (edition 2024)
- Cargo workspace
- [`aoc-parse`](https://docs.rs/aoc-parse) — парсинг puzzle input

UTF-8 для исходников и документации.

## Структура

```
aoc_rust/
├── Cargo.toml          # workspace + binary package aoc_rust
├── AGENTS.md
├── FUTURE.md           # wishlist всех модулей (единственный)
├── docs/Parse.md       # parse spec (Scala-aligned)
├── cli/                # bat/скрипты запуска
├── mckey-parse-derive/ # #[derive(Parse)] proc-macro
├── mckey-lib/          # shared library
│   └── src/
│       ├── console/    # ANSI-цвета
│       ├── geometry/   # Pos, Dir, Rect, Walker, lattice
│       ├── grid/       # Grid / MapGrid
│       ├── traverse/   # bfs…A*, flood, components (PathResult)
│       ├── intervals/  # Interval, IntervalSet (1D closed ranges)
│       ├── parse/      # Parse, Lines, Sep, Blocks, format derive
│       ├── memo.rs     # memo / memo_rec (local cache DP)
│       ├── memory.rs   # TrackingAllocator
│       └── puzzle/     # Solution, entry, runner, IntoAnswer, …
└── src/
    ├── main.rs         # entry: year registrations
    ├── year{YYYY}.rs   # mod dayNN; + registrations()
    └── year{YYYY}/
        └── day{NN}.rs  # одно решение = один файл
```

## Сборка и запуск

```powershell
cargo build
cargo test
cargo run                 # сводка по дням default year (2024)
cargo run -- 2024         # сводка по 2024 (real only)
cargo run -- 1            # один день default year (samples display + real)
cargo run -- 2024 1       # Day 01 of 2024
cargo test -p mckey-lib
cargo test -p aoc_rust
```

Скрипты:

```powershell
.\cli\run.bat             # = cargo run
.\cli\run.bat 2024 1      # = cargo run -- 2024 1
.\cli\test.bat
.\cli\day.bat 1           # один день (default year)
.\cli\day.bat 2024 1      # year + day
```

## Добавление нового дня

1. Создать `src/year{YYYY}/day{NN}.rs` (или из IDE-шаблона — см. ниже).
2. `impl Solution for DayNN` + `#[test] fn run` (`mckey_lib::run::<DayNN>()`).
3. Подключить модуль: `mod dayNN;` в `src/year{YYYY}.rs`.
4. Добавить в список: `entry::<dayNN::DayNN>()` в `registrations()`.
5. При новом годе: `mod year{YYYY};` в `main.rs`, файл `year{YYYY}.rs`, и `all_registrations()` в `main.rs`.

Sample-данные — в `Solution::samples()`; IDE ▶ `run::<T>()` проверяет и печатает samples + real.  
`cargo run -- YYYY` (year summary) — **только real input**.  
`cargo run -- YYYY N` — samples (display) + real.

### Запуск из RustRover / IDEA

В каждом day-файле — **обязательный** source-level test (иначе IDE не рисует ▶):

Три режима (каждый — отдельный `#[test]` со своей ▶):

| Режим | Вызов | Что делает |
|-------|--------|------------|
| Только samples | `run_samples::<T>()` | проверка `T::samples()`, без real |
| Только real | `run_real::<T>()` | real input + отчёт, без samples |
| Samples + real | `run::<T>()` | assert samples + печать samples + real |

```rust
#[test]
fn run() {
    mckey_lib::run::<Day01>(); // (3) оба
}

// опционально:
// #[test] fn samples() { mckey_lib::run_samples::<Day01>(); }
// #[test] fn real()    { mckey_lib::run_real::<Day01>(); }
```

**Почему не `fn main()`:** в crate уже есть `main` (`src/main.rs`).  
`fn main` внутри `dayNN.rs` — обычная функция модуля, **не** entrypoint и без ▶ как у binary.  
Второй binary-`main` в том же package нельзя. Для gutter в day-файле — только `#[test]`.

**Конфиг «AoC Day ask»** — `cargo run -- --ask`.  
Ещё: **AoC Year 2024**, **AoC Tests** в `.run/`.

### IDE: File Templates + Live Templates

Каталог: [`ide/rustrover/`](ide/rustrover/) (см. README там).

**File Templates** (New → …):

```powershell
Copy-Item -Force ide\rustrover\fileTemplates\* .idea\fileTemplates\
```

**Live Templates** (RustRover 2026: **без** `groovyScript` — он даёт пусто):

- Import: `ide/rustrover/liveTemplates/AoC.xml` (см. `SETUP.md`)
- **`aocday`**: файл `day03.rs` → YEAR+TITLE; struct/day из имени
- **`aocalt`**: файл `day02filter.rs` (`day`+DD+alt) → YEAR+TITLE; `Day02Filter` / `filter` из имени

Не забудь `mod dayNN;` и `entry::<...>()` в year-модуле.

### Шаблон вручную

```rust
use mckey_lib::prelude::*;
// or selective: use mckey_lib::{Answer, DayMeta, …};

pub struct Day02;

#[test]
fn run() {
    mckey_lib::run::<Day02>(); // или run_samples / run_real
}

impl Solution for Day02 {
    type Parsed = Vec<i32>;

    const META: DayMeta = DayMeta {
        year: 2024,
        day: 2,
        title: "Title",       // "" → "Year 2024 Day 02"
        alt: None,            // Some("bitset") for alts
    };

    const EXPECTED: Expected = Expected::NONE;
    // or: Expected::both(1, 2)
    // or: Expected { part1: Some(1), part2: None }

    fn samples() -> Vec<SampleTest> {
        // SampleTest::both("…", SAMPLE, 18, 9)
        // SampleTest::new("…", SAMPLE, Some(18), None::<i32>)
        vec![]
    }

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        let _ = data;
        None
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        let _ = data;
        None
    }
}

impl AutoParse for Day02 {} // default parse, если Parsed: Parse

// нестандартный parse (regex) — без AutoParse:
// impl SolutionParse for Day03 {
//     fn parse(input: &str) -> Self::Parsed { parse_regex(input) }
// }
```

## Framework API (`mckey-lib`)

- `Solution` — `META`, `EXPECTED`, `Parsed`, `part1`/`part2`, `samples` (`Parsed` без bound)
- `AutoParse` — пустой marker: default `parse` через `Parsed: Parse` (дни 01/02/04/…)
- `SolutionParse` — `parse`; blanket для `AutoParse`, иначе явный impl (day03 regex)
- `DayMeta` — const struct: `year`, `day`, `title`, `alt`
- `Expected` — const struct: `part1`/`part2` as `Option<i64>` (`NONE`, `both`)
- `entry::<S>()` — type-erased `DayRegistration`
- `for_year` / `for_day` / `registered_years` — filter explicit lists
- `run_solution` — parse once + measure parse/part1/part2
- `run_samples::<S>()` — (1) только samples
- `run_real::<S>()` — (2) только real + отчёт
- `run::<S>()` — (3) samples + real
- `DayRunner::run` / `run_and_print` — один день (samples display + real)
- `DayRunner::run_real_only` — только real (year summary)
- `run_year(year, regs)` — сводная таблица (real only)
- `Answer`, `ExpectedResult`, `SampleTest`
- `TrackingAllocator` — peak-heap (`#[global_allocator]` в binary)
- `FileLoader` — чтение входов
- `prelude` — `use mckey_lib::prelude::*` → `Pos`, `Dir`, `Grid`, `CharGrid`, `Solution`,
  `Answer`, `IntoAnswer`, `Expected`, `SampleTest`, `Parse`, `Parser`, `Lines`, `Sep`, `parse_input`, …
- `parse` — declarative input (`Parse`, ladder `Vec`/`HashSet`, `#[derive(Parse)]` + `#[format]`, `Parser`)
- `IntoAnswer` — `x.to_answer()` → `Answer`; `x.answer()` → `Option<Answer>`
- `memo` / `memo_rec` — plain vs recursive local cache (`memo(|k| …)`, `memo_rec(|f, k| …)`)
- `geometry` / `grid` / `traverse` — as modules; search not on `Grid`

```rust
use mckey_lib::prelude::*;
use mckey_lib::traverse::bfs;

let open = |p: &Pos| g.near(*p, &Dir::AXIS, |_, c| *c != '#');
let r = bfs(start, open, |n, _| *n == end);
```

### Парсинг input

Предпочтительно **`mckey_lib::parse`** (спека: [`docs/Parse.md`](docs/Parse.md); RFC superseded).
Синтаксис совпадает со Scala `@fmt`. `aoc-parse` остаётся escape hatch.

| Слой | Когда | Пример |
|------|--------|--------|
| **1** | type-driven + лестница `blocks ≻ line ≻ "," ≻ hws ≻ glued` | `Vec<i32>`, `Vec<(i32,i32)>`; `Lines`/`Blocks`/`Sep` — override |
| **2** | `#[derive(Parse)] #[format]` | **разворачивается в Layer 3** |
| **3** | [`Parser`] / комбинаторы | `sep_by`, `lines`, `blocks`, `glued`, `many`, `opt`, `attempt`, `cut`, `extract` |
| **4** | domain next to the type | `Dir`, `Pos`, `CharGrid` |
| escape | char-stream / fuzzy | `aoc_parse::parser!`, regex |

```rust
use mckey_lib::prelude::*; // Parse, Parser, Lines, Sep, parse_input, …

// Слой 1
let pairs: Vec<(i32, i32)> = parse_input(input);
let row: Vec<i32> = parse_input("1,2,3");

// Слой 2
#[derive(Parse)]
#[format("{before}|{after}")]
struct Rule { before: i32, after: i32 }

#[derive(Parse)]
#[format("{rules:line}\n\n{prints:line}")]
struct Input {
    rules: HashSet<Rule>,
    prints: Vec<Vec<i32>>,
}
```

Коллекция в смешанном `#[format]` требует явный `:spec`: `:hws` `:line` `:blocks` `:glued` `:comma`,
quoted (`{xs:', '}`) или exact (`{vals:,}`). `{vals:comma}` = Layer-1 padded CSV.
Пустой `{field:}` — ошибка. `strip_margin` только при `#[format(margin = true, "…")]`.
`~` — optional horizontal space; `~~` — литерал `~`. Пробел в шаблоне точный.
Листья **не** skip leading whitespace. `bool` — только `true`/`false` (не SelfDelimited).
Bounded leaves (`i32`, `Dir`, `Pos`, …; **не** `bool`) не режутся до следующего литерала
(`{from}-{to}` = Int, `-`, Int). Кастомный лист: `#[delimited]` на поле.
Имена в шаблоне сверяются с полями; все поля должны быть в шаблоне.
Однополевая структура может без `#[format]`.
Product-enum: `#[format]` на варианте (полный rewind; furthest error + committed cursor).
Unit-enum: имя ignore-case, **без** first-letter shortcut.

Нет в шаблоне: `{name?}`, `{_}`, `#chars`/`#dirs`. Опциональность — Layer 3 `Parser::opt`.
Кривая коллекция committed для `|` / `.opt`; `.attempt` снимает commit, `.cut` ставит.

Сырой **`aoc-parse`** (реэкспорт `mckey_lib::aoc_parse`) — когда нужен char-stream DSL:

```rust
use aoc_parse::{parser, prelude::*};
let p = parser!(lines(i32 " "+ i32));
```

`Solution::parse` вызывается **один раз** на input; `part1`/`part2` получают `&Parsed`.

### Метрики

| Режим | Что показывается |
|-------|------------------|
| Один день | Load, Parse, Part1, Part2 (time + mem), Total |
| Год | Total time + mem на день (parse+parts), ответы |

### Статусы

| Статус     | Метка | Смысл                                      |
|------------|-------|--------------------------------------------|
| Verified   | `[V]` | совпало с expected                         |
| Failed     | `[X]` | не совпало с expected                      |
| Unknown    | `[?]` | есть ответ, expected не задан              |
| Unsolved   | `[-]` | `partN` вернул `None`                      |
| Error      | `[!]` | panic / IO error                           |

## Входные файлы

Вне репозитория:

```text
d:\YandexDisk\Devs\AoC\AoCInput\<year>\day<DD>.txt
```

Linux: `~/Devs/AoC/AoCInput/<year>/day<DD>.txt`

Не коммитить puzzle inputs.

## Конвенции

- Комментарии на уровне функций (doc-comments `///`).
- Существенные изменения — `git commit`.
- Общение с агентом — на русском.
- Не копировать inputs в репозиторий.
- Альтернативные решения: отдельный struct + `META.alt: Some("name")` + `entry::<...>()`.
