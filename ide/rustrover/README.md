# RustRover / IntelliJ — шаблоны AoC

## Live Templates (RR-262: без groovyScript)

На RustRover 2026 `groovyScript` часто возвращает **пусто** — не используем.

| Abbreviation | Имя файла | Вводишь | Результат |
|--------------|-----------|---------|-----------|
| **`aocday`** | `day03.rs` | YEAR, TITLE | `Day03`, `day: 3` |
| **`aocalt`** | `day02filter.rs` | YEAR, TITLE | `Day02Filter`, `day: 2`, `alt: "filter"` |

Имя alt-файла: **`day` + DD + label** → `day01filter`, `day10bfs`, …

### Import

1. Удали старые `aocday` / `aocalt`  
2. Import → [`liveTemplates/AoC.xml`](liveTemplates/AoC.xml)  
3. Context → **Rust**

Подробности: [`liveTemplates/SETUP.md`](liveTemplates/SETUP.md)

### aocday

```text
New File → day03.rs → aocday<Tab> → YEAR / TITLE
```

### aocalt

```text
New File → day02filter.rs → aocalt<Tab> → YEAR / TITLE
→ Day02Filter, day: 2, alt: "filter"
```

После шаблона: `mod …` + `entry::<…>()` в `year{YYYY}.rs`.

---

## File Templates

```powershell
Copy-Item -Force ide\rustrover\fileTemplates\* .idea\fileTemplates\
```

**New → AoC Day** — все поля вручную, но всегда стабильно.
