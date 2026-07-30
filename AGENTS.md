# AGENTS.md

## Цель проекта

Rust-workspace для решения задач [Advent of Code](https://adventofcode.com).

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
├── cli/                # bat/скрипты запуска
├── mckey-lib/          # shared library
│   └── src/
│       ├── console/    # ANSI-цвета
│       └── puzzle/     # Day, DayRunner, FileLoader, OutputFormatter
└── src/
    ├── main.rs         # entry: run year summary
    └── year{YYYY}/
        ├── mod.rs
        └── day{NN}.rs  # одно решение = один файл
```

## Сборка и запуск

```powershell
cargo build
cargo test
cargo run                 # сводка по дням default year (2024)
cargo run -- 2024         # сводка по 2024
cargo run -- 1            # один день default year
cargo run -- 2024 1       # Day 01 of 2024 (sample + real input)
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

1. Создать `src/year{YYYY}/day{NN}.rs`.
2. Реализовать `struct DayNN` + `impl Day for DayNN`.
3. Заполнить `meta`, `expected`, `tests`, `part1`, `part2`.
4. Зарегистрировать в `src/year{YYYY}/mod.rs` → `all_days()`.
5. При необходимости добавить `mod year{YYYY};` в `main.rs`.

Шаблон:

```rust
use mckey_lib::{Answer, Day, DayMeta, ExpectedResult, SampleTest};

pub struct Day02;

impl Day for Day02 {
    fn meta(&self) -> DayMeta {
        DayMeta::new(2024, 2, "Title")
    }

    fn expected(&self) -> ExpectedResult {
        ExpectedResult::default()
    }

    fn tests(&self) -> Vec<SampleTest> {
        vec![]
    }

    fn part1(&self, input: &str) -> Option<Answer> {
        let _ = input;
        None
    }

    fn part2(&self, input: &str) -> Option<Answer> {
        let _ = input;
        None
    }
}
```

## Framework API (`mckey-lib`)

- `Day` — trait решения: `meta`, `expected`, `tests`, `part1`, `part2`
- `DayMeta` — year / day / title / alt
- `ExpectedResult` — эталон для real input
- `SampleTest` — sample input + expected
- `Answer` — `I64` / `U64` / `Text` (с `From` для чисел и строк)
- `DayRunner::run` / `run_and_print` — один день
- `run_year(year, days)` — сводная таблица
- `FileLoader` — чтение входов

### Парсинг input

Используй **`aoc-parse`** (реэкспорт: `mckey_lib::aoc_parse`):

```rust
use aoc_parse::{parser, prelude::*};

let p = parser!(lines(i32 " "+ i32));
let pairs: Vec<(i32, i32)> = p.parse(input).unwrap();
```

Типичные паттерны: `lines(...)`, `section(...)`, `repeat_sep(...)`, `u64 "x" u64`, `string(alpha+)`.

### Статусы

| Статус     | Метка | Смысл                          |
|------------|-------|--------------------------------|
| Verified   | `[V]` | совпало / expected не задан    |
| Failed     | `[X]` | не совпало с expected          |
| Unsolved   | `[?]` | `partN` вернул `None`          |
| Error      | `[!]` | panic / IO error               |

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
- Альтернативные решения: `DayMeta::with_alt(..., "alt")` + отдельный struct.
