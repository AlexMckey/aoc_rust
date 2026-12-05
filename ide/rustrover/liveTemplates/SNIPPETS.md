# Live Templates (ручной ввод в RustRover)

Импорта XML-шаблонов с переменными в RR 2026 нет / ломается — заводить **Settings → Editor → Live Templates → +** вручную.

Группа: `AoC`. Context: `Rust` (и `Other` если gutter/outside).

**Планируем только:** `aocray`, `aocnear`, `aoctraverse`.  
Остальное — после review day-кода (2+ повтора).

Abbreviation → Tab (или настройка expand).

---

## 1. `aocray` — луч / word along Dir

**Description:** AoC grid ray from pos in dir  

**Template text:**

```text
$GRID$.ray($START$, $DIR$)
    .map(|(_, c)| *c)
    .take($N$)
    .eq($EXPECTED$.chars())
```

**Variables:**

| Name | Expression | Default | Skip if defined |
|------|------------|---------|-----------------|
| GRID | | `g` | no |
| START | | `start` | no |
| DIR | | `dir` | no |
| N | | `4` | no |
| EXPECTED | | `"XMAS"` | no |

**Типичный use:** word-search (`is_word`).

Вариант «только chars»:

```text
$GRID$.ray($START$, $DIR$).map(|(_, c)| *c)
```

(второй template не заводим — править вручную).

---

## 2. `aocnear` — neighbors closure for traverse

**Description:** AoC near closure for bfs/flood  

**Template text:**

```text
|p| $GRID$.near(*p, &$DIRS$, |_, c| $PASSABLE$)
```

**Variables:**

| Name | Expression | Default | Skip if defined |
|------|------------|---------|-----------------|
| GRID | | `g` | no |
| DIRS | | `Dir::AXIS` | no |
| PASSABLE | | `*c != '#'` | no |

**Примеры после expand:**

- open cells: `*c != '#'`
- same letter: `*c == label` (подправить)
- 8-way: `Dir::ALL8`

---

## 3. `aoctraverse` — обобщённый BFS/flood/dijkstra

**Description:** AoC traverse bfs + near  

**Template text:**

```text
use mckey_lib::traverse::$ALGO$;

let $NEIGH$ = |p: &Pos| $GRID$.near(*p, &$DIRS$, |_, c| $PASSABLE$);
let $RESULT$ = $ALGO$($START$, $NEIGH$, $GOAL$);
```

**Variables:**

| Name | Expression | Default | Skip if defined |
|------|------------|---------|-----------------|
| ALGO | | `bfs` | no |
| NEIGH | | `open` | no |
| GRID | | `g` | no |
| DIRS | | `Dir::AXIS` | no |
| PASSABLE | | `*c != '#'` | no |
| RESULT | | `r` | no |
| START | | `start` | no |
| GOAL | | `\|n, _\| *n == end` | no |

**После expand — варианты ALGO (править руками):**

| ALGO | GOAL / args |
|------|-------------|
| `bfs` | `\|n, _\| *n == end` или `\|_, _\| false` (flood via dist) |
| `flood` | только `(start, neigh)` — **убрать** 3-й arg вручную |
| `dijkstra` | neigh → `(Pos, i64)`; goal same shape |

Минимальный **flood-only** (если часто) — не плодим 4-й template; из `aoctraverse` удалить goal:

```text
use mckey_lib::traverse::flood;
let open = |p: &Pos| g.near(*p, &Dir::AXIS, |_, c| *c != '#');
let area = flood(start, open);
```

---

## File templates (напоминание)

Уже есть `aocday` / `aocalt` в `AoC.xml` / fileTemplates — skeleton day.  
При обновлении: `use mckey_lib::prelude::*;`, return `.answer()`.

---

## Review process

Раз в несколько days:

1. Ищем copy-paste ≥2 раз  
2. Если паттерн стабильный → 1 abbrev сюда + в Settings  
3. Не добавлять «на всякий» (`aocans`, `aocpre`, …)
