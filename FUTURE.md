# FUTURE — wishlist всего workspace

Единый backlog «хотелок» для **`aoc_rust`** + **`mckey-lib`**.  
Не roadmap со сроками: пункты ждут **реальную боль** из days или явный запрос.

| Правило | |
|---------|--|
| Где жить | **только** этот файл (корень репо) |
| API surface | rustdoc модулей + `AGENTS.md` |
| Когда реализовать | 2+ day с одним boilerplate **или** профилинг **или** запрос |
| После реализации | вычеркнуть / перенести в § Done |

---

## Как читать приоритеты

| Метка | Смысл |
|-------|--------|
| **near** | обозримо полезно; низкая стоимость или часто встречается в AoC |
| **later** | имеет смысл, но после боли / крупнее |
| **maybe** | редко; day-local пока хватает |
| **never** / closed | сознательно не делаем / закрыто |

---

## 1. `mckey_lib::geometry` (discrete grid geometry)

| ID | Идея | Зачем | Prio |
|----|------|-------|------|
| G1 | `Pos3` / `Dir3` / `Rect3` | 3D-дни | later |
| G2 | `Rect::is_corner` / edge helpers polish | perimeter/corners | maybe |
| G3 | `Dir` arrows / pretty tables для debug map | печать карт | maybe |
| G4 | Walker + grid helpers | — | **closed** — `g.step(w.pos, w.dir)` достаточно |
| G5 | hex / cube coords | hex grids | maybe |
| G6 | **continuous** geom (см. §11) | real geometry days | later |

---

## 2. `mckey_lib::grid`

| ID | Идея | Зачем | Prio |
|----|------|-------|------|
| GR1 | **BitGrid** / bitset visited | huge dense flood | later |
| GR2 | **MutableGrid** / Builder | freeze / fluent build | later |
| GR3 | **`*Around`** (rot/flip around point) | sparse transforms | later |
| GR4 | windows / blocks / pad / stack | image kernels | maybe |
| GR5 | `rows()` / `col(x)` | ergonomics | near |
| GR6 | `find_eq` / `count_eq` | sugar | maybe |
| GR7 | MapGrid orientations | sparse jigsaw | maybe |
| GR8 | `FixedGrid` const size | zero-alloc | **never** default |
| GR9 | digit / number runs on `CharGrid` | gears-like | later — 2+ days |
| GR10 | render helpers | debug / viz | maybe |

**Уже есть:** dense/sparse, `near`, `step`, `ray`, flip/rot/orientations, `Index`.

---

## 3. `mckey_lib::traverse`

| ID | Идея | Зачем | Prio |
|----|------|-------|------|
| T1 | 0-1 BFS | рёбра 0/1 | later |
| T2 | Bidirectional BFS | huge state | maybe |
| T3 | Union–Find | incremental regions | later |
| T4 | Bellman–Ford / FW | negative / all-pairs | maybe |
| T5 | optional `pathfinding` feature | exotic algos | maybe |
| T6 | dense BFS + BitGrid visited | perf | later |
| T7 | path → `Vec<Dir>` | reconstruct | maybe |
| T8 | multi-goal API polish | rare | maybe |

**Не делаем:** BFS на `Grid`; `pathfinding` как core.

---

## 4. `mckey_lib::puzzle` (runner / answers)

| ID | Идея | Зачем | Prio |
|----|------|-------|------|
| P1 | richer sample fail diff | debug | near |
| P2 | `Answer` From `isize` / `u128` / `i128` | rare sizes | later |
| P3 | **year summary: parallel days only** | slow full-year run | later |
| P4 | progress / quiet CLI flags | UX | maybe |
| P5 | expected answers sidecar file | less recompile | maybe |
| P6 | parse error + line context | aoc-parse fails | later |
| P7 | mem report polish / optional off | noise | maybe |

**P3 scope (зафиксировано):**

| Параллелить | Вердикт |
|-------------|---------|
| дни в `run_year` | **да** (opt-in), дни независимы |
| part1 ∥ part2 | **нет** — излишне, ломает/засоряет measure |
| samples ∥ real | **нет** — излишне |

**Уже есть:** Solution, samples/real, Expected, IntoAnswer, metrics.

---

## 5. `mckey_lib::parse` (AocParse overlay)

Спека: [`docs/Parse.md`](docs/Parse.md) (синтаксис = Scala `Parse.md`). RFC superseded.

| ID | Идея | Зачем | Prio |
|----|------|-------|------|
| AP1 | Layer 1 wrappers + trait | day01/02/grid | ✅ лестница `blocks ≻ line ≻ "," ≻ hws ≻ glued` |
| AP2 | `#[derive(Parse)]` + `#[format]` | named fields | ✅ `{name:spec}` `:hws/:line/:blocks/:glued/:comma`, `margin = true`, `#[delimited]` |
| AP3 | unit + product enum | Dir-like / Cmd | ✅ ignore-case полного имени; rewind; furthest error; без first-letter |
| AP4 | `render` / `Display` from format | round-trip tests | **closed** — parse-only, как Scala |
| AP5 | richer diagnostics (path + snippet + caret) | debug | ✅ committed flag, detached error, flatten `one of` |
| AP6 | multi-char const `Sep` / `SepBy` | `", "` without format | **closed** — spec в шаблоне / `sep_by` |
| AP7 | `{_}` / `{name?}` / `#chars`/`#dirs` | Card / optional tail | **closed** — нет в Scala v1; `:hws` / `:glued` / Layer-3 `opt` |
| AP8 | codegen → `aoc_parse::parser!` | RFC R3 alternative | **closed** — own cursor is enough |

---

## 5b. `mckey_lib` прочее

| ID | Идея | Зачем | Prio |
|----|------|-------|------|
| C1 | no-color / theme | CI / Windows | maybe |
| C2 | TrackingAllocator docs | interpret mem | near (docs) |
| C3 | prelude | day imports | ✅ `mckey_lib::prelude` |
| C4 | **`memo` / `memo_rec`** thin (no `Memo` type, no `cached` crate) | local DP | ✅ |

---

## 6. Binary `aoc_rust` / years / days

| ID | Идея | Зачем | Prio |
|----|------|-------|------|
| B1 | day scaffold CLI | ceremony | later |
| B2 | default year config | not always 2024 | near |
| B3 | multi-year registration polish | many years | later |
| B4 | alt listing in summary | many alts | later |
| B5 | bench mode | compare alts | maybe |

---

## 7. IDE / DX

| ID | Идея | Зачем | Prio |
|----|------|-------|------|
| I1 | live templates: **ray**, **near**, **traverse** (обобщ.) | speed | ✅ вручную в RR |
| I2 | file template sync docs | onboarding | maybe |
| I3 | `cli/*.bat` parity | Windows | maybe |
| I4 | snapshot tests console | format | later |

**I1 ✅** — `aocray` / `aocnear` / `aoctraverse` заведены вручную в RR.  
Справка: [`ide/rustrover/liveTemplates/SNIPPETS.md`](ide/rustrover/liveTemplates/SNIPPETS.md).

**Процесс:** периодически смотреть day-код и **предлагать** новые templates только при 2+ повторах.

File templates (`aocday` / `aocalt`) — отдельно; при правке: `prelude::*`.

---

## 8. Docs / hygiene

| ID | Идея | Зачем | Prio |
|----|------|-------|------|
| D1 | обновлять этот файл при shipping | backlog ≠ код | **ongoing** |
| D2 | architecture blurb в AGENTS | onboarding / agent context | near |
| D3 | CHANGELOG | история breaking/API без git archaeology | maybe |

### D1 — FUTURE.md hygiene (ongoing)

После реализации хотелки (или сознательного закрытия):

1. В таблице: `✅` / `**closed**` + краткая пометка (как C3, C4, I1, G4, X3).
2. Краткий note под таблицей, если был scope-lock (как P3, X1).
3. Строка в § **Done** (индекс).
4. Убрать из **Suggested near-term** (или сдвинуть очередь).
5. **Не** плодить второй FUTURE в `mckey-lib/` / packages.

Триггер: любой ship API / runner / IDE template / tooling из этого файла.  
Не обязательно на каждый day-solve — только когда меняется lib/DX surface.

### D2 — architecture blurb в AGENTS.md

Короткий § (≈15–40 строк) **после** «Структура» или вместо разрастания tree:

| Тема | Содержание |
|------|------------|
| Слои | binary `aoc_rust` (days + registration) → `mckey-lib` (puzzle runner, geometry, grid, traverse, memo, …) |
| Data flow | input → `parse` once → `part1`/`part2` на `&Parsed`; samples vs real; year summary = real only |
| Type-erasure | `entry::<S>()` / `DayRegistration`; `for_year` / `for_day` |
| Metrics | load / parse / parts; `TrackingAllocator` peak heap |
| Inputs path | вне репо (`AoCInput/…`); session rules → X1, не дублировать длинно |
| Где API | rustdoc модулей; wishlist → **только** `FUTURE.md` |

**Не:** полный design doc, диаграммы mermaid «на всякий», дублировать таблицы FUTURE.  
**Да:** «куда смотреть» + инварианты, чтобы агент/человек не ломали runner/day conventions.

### D3 — CHANGELOG

| Вопрос | Вердикт (черновик) |
|--------|---------------------|
| Файл | `CHANGELOG.md` в корне (Keep a Changelog-ish) |
| Объём | **mckey-lib** public API + runner/CLI UX + IDE templates, которые ломают workflow |
| Не писать | day-solutions, private refactors, «fixed typo» |
| Формат | `## [Unreleased]` + dated sections; Breaking / Added / Changed / Fixed |
| Когда | maybe — пока история короткая, `git log` + FUTURE Done хватает; завести при 1-м breaking lib или внешнем consumer |

Альтернатива **вместо** отдельного файла: § «Recent lib changes» в AGENTS (короткий, last N) — только если CHANGELOG кажется overkill.

---

## 9. Inputs / tooling (вне lib)

| ID | Идея | Зачем | Prio |
|----|------|-------|------|
| X1 | download input script | convenience | later |
| X2 | clear early missing-input error | UX | near |
| X3 | sample-only CI without real inputs | — | **closed** — `run_samples` / tests без real уже ок |

### X1 — session (зафиксировано)

**Допустимо только:**

1. **Env:** `AOC_SESSION` (значение cookie session с adventofcode.com)  
2. **Файл:** `<AoCRoot>/.aoc_session` рядом с `AoCInput/`  
   (напр. `d:\YandexDisk\Devs\AoC\.aoc_session` / `~/Devs/AoC/.aoc_session`)

**Нельзя:** коммитить session/inputs в git; хранить session внутри `aoc_rust/`.

Скрипт — внешний (bat/ps1), пишет в `AoCInput/<year>/day<DD>.txt`.

---

## 10. Explicitly **never** / closed

- sqrid / const-size maps as default  
- search methods on `Grid`  
- `pathfinding` as traverse core  
- inputs / session in git  
- second `main` in day files  
- duplicate FUTURE under packages  
- **G4** Walker+grid helpers  
- **X3** sample-only CI special case  
- part1∥part2 parallel; samples∥real parallel  

---

## 11. Planned modules (approved) — sketch API

Реализовывать **по боли** (2+ days), не пакетом «всё сразу».  
Ниже — целевой surface (черновик ≤15 строк на модуль).

### N1 — `numutil` (or `ints`)

```text
// integer helpers for AoC
gcd(a,b) lcm(a,b)          // i64/i128
mod_pow(base, exp, m)
mod_inv(a, m) -> Option    // m prime or gcd=1
ilog10 / digit_count / digits(n) -> Vec
saturating / checked wrappers as needed
```

Prio: **near–later**.

### N2 — `cycle` (CycleOps)

```text
// state simulation: detect period, jump ahead
detect_cycle(iter_or_fn) -> CycleInfo { start, len }
// Floyd / Brent on Hashable state
value_after(n, step_fn, start) -> State   // uses cycle if n large
// optional: first_repeat, rho diagnostics
```

Prio: **later**.

### N3 — `intervals` (1D ranges) — **done**

`mckey-lib/src/intervals/`: closed inclusive `Interval` (`i64`) + `IntervalSet`
(sorted, disjoint, adjacent-merged). Empty = inverted bounds. See module docs.

### N4 — `Segment` (1D) + continuous geom note

**1D segment** ≈ covered by `intervals::Interval` — не отдельный зоопарк.

**Continuous 2D** (не integer grid `Pos`) — отдельная ветка geometry:

```text
// continuous (f64 or rational later)
struct Point2 { x, y: f64 }
struct Line2 / Ray2 / Seg2
  intersect, orientation, on_segment
  distance_point_line / dist_seg_seg (if needed)
// NOT replacing Pos/Dir/Rect lattice — orthogonal module e.g. geometry::euclid
```

Prio: **later** (после 2+ continuous-geom days). Discrete grid остаётся default.

---

## Done (индекс)

| Область | Что |
|---------|-----|
| geometry discrete | Pos, Dir, Rect, Walker, lattice |
| grid | dense/sparse, near, step, ray, flip/rot, Index |
| traverse | BFS…A*, flood, components, count paths, dfs, topo |
| puzzle | runner, Expected, IntoAnswer, metrics |
| prelude | `use mckey_lib::prelude::*` |
| memo | `memo` (plain), `memo_rec` (recursive) |
| IDE | I1 live templates `aocray` / `aocnear` / `aoctraverse` (вручную) |
| parse | AP1–AP5: Scala-aligned layers 1–4, commit protocol, `:comma`, `margin`, `attempt`/`cut` |
| docs | AGENTS.md, this FUTURE.md, AocParse_RFC.md |

---

## Suggested near-term

1. **P1** — sample fail diff  
2. **B2** / **X2** — default year + missing input polish  
3. **N1** numutil — when first day pain  

Done recently: **AP1–AP5** parse = Scala syntax + commit protocol, **C3** prelude, **C4** memo, **I1** live templates.  
Тяжёлое (BitGrid, year-parallel P3, continuous geom, cycle) — по серии days.

---

## Шаблон новой хотелки

```markdown
| ID | Идея | Зачем | Prio |
|----|------|-------|------|
| XX | … | … | near / later / maybe |
```
