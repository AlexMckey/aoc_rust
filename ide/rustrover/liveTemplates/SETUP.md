# Live Templates — RustRover 2026 (RR-262)

`groovyScript` на RR-262 часто даёт **пусто** — не используем.  
Всё из **имени файла** + встроенные `concat` / `capitalize` / `regularExpression`.

## Import

1. Удали старые `aocday` / `aocalt`  
2. Import → `AoC.xml`  
3. Context → **Rust**

---

## aocday (основное)

| Файл | Expand | Вводишь |
|------|--------|---------|
| **`day03.rs`** | `aocday`+Tab | YEAR, TITLE |

| Variable | Expression | Из `day03.rs` |
|----------|------------|----------------|
| NAME | `capitalize(fileNameWithoutExtension())` | `Day03` |
| DAY | `regularExpression(fileNameWithoutExtension(), "^day0*", "")` | `3` |

---

## aocalt (альтернатива) — да, из файла

Имя файла: **`day` + DD + alt** (lowercase):

| Файл | Struct | day | alt |
|------|--------|-----|-----|
| `day02filter.rs` | `Day02Filter` | `2` | `filter` |
| `day01filter.rs` | `Day01Filter` | `1` | `filter` |
| `day10bfs.rs` | `Day10Bfs` | `10` | `bfs` |

| Expand | Вводишь |
|--------|---------|
| `aocalt`+Tab | только YEAR, TITLE |

### Expressions (Edit Variables)

В UI появляются **только** переменные из Template text (`$YEAR$`, `$TITLE$`, `$ALT$`, `$DAY_NUM$`, `$NAME$`).  
Промежуточный `DAY_PAD` **добавить нельзя** — выражения вложены прямо в `DAY_NUM` / `NAME`.

| Name | Expression | Skip | Default |
|------|------------|------|---------|
| YEAR | | ☐ | `"2024"` |
| TITLE | | ☐ | `"Title"` |
| ALT | `regularExpression(fileNameWithoutExtension(), "^day[0-9]+", "")` | ☑ | `"filter"` |
| DAY_NUM | `regularExpression(regularExpression(fileNameWithoutExtension(), "^day([0-9]+).*$", "$1"), "^0", "")` | ☑ | `"1"` |
| NAME | `concat("Day", regularExpression(fileNameWithoutExtension(), "^day([0-9]+).*$", "$1"), capitalize(regularExpression(fileNameWithoutExtension(), "^day[0-9]+", "")))` | ☑ | `"Day01Filter"` |

Порядок: YEAR → TITLE → ALT → DAY_NUM → NAME.

### Workflow

```text
src/year2024/day02/day02filter.rs   (или day02filter.rs рядом)
aocalt<Tab>
YEAR=2024, TITLE=Red-Nosed Reports
→ Day02Filter, day: 2, alt: "filter", run::<Day02Filter>()
```

В `mod.rs`: `mod day02filter;`  
В `year2024.rs`: `entry::<day02::Day02Filter>()`

---

## Если поля пустые

- Expand только в **сохранённом** файле с правильным именем (`day02filter.rs`), не Untitled.  
- Default value — **в кавычках**: `"2024"`.  
- Skip if defined ☑ у вычисляемых полей.
