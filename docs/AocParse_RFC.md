RFC-0001: AocParse — декларативный синтаксис парсинга входных данных AoC
Статус: **superseded** · Актуальная спека: [`Parse.md`](Parse.md) (синтаксис = Scala `mckey_lib.parser.Parse.md`).
Черновик ниже сохранён как история: `$field`, `${field % sep}`, `render`, пробел-как-`\s+` — отвергнуты.

Статус (исторический): draft · Версия: 0.1 · Целевые платформы: Scala 3.4+, Rust 1.80+ Авторы: дизайн выведен из ревизии существующих Read/Parser (Scala) и aoc_parse (Rust)
0. Резюме принятых решений
#
Решение
Обоснование

D1
Трёхслойная архитектура: вывод из типа → format-шаблон → комбинаторы
60% задач закрываются нулём строк, 35% — одной строкой, 5% — падением на нижний слой

D2
Разделитель живёт в format-строке, а не в типе поля
тип поля остаётся чистым List[Int]; никаких .value, никаких конверсий

D3
Поля связываются по именам, а не по индексам regex-групп
опечатка ловится компилятором, а не рантаймом

D4
Парсер локален (в derives/#[derive]), а не глобален (given Read[List[Int]])
снимает коллизии «два разных List[Int] в задаче»

D5
Regex — не основной клей, а один из терминалов
"""(?s)(.+)-to-(.+) map:\n(.+)""" нечитаем и не отлаживаем

D6
Шаблон симметричен format! → бесплатный render
property-тест parse ∘ render == id

D7
Нижний слой — классические парсер-комбинаторы
проверенная десятилетиями композиционная модель ilyasergey.net, doma.dev

Ключевой инвариант всего дизайна:
Тип описывает, что это за данные. Шаблон описывает, как они записаны в файле. Второе никогда не протекает в первое.
1. Мотивация
1.1 Проблемы текущего Scala-Read
// было: Year2023Day02 — 5 given на 3 сущности
given Read[Game]  = Class.fromRegex("""Game (\d+): (.+)""".r)
given Read[Round] = Class.fromRegex("""(.+)""".r)      // тавтология
given Read[Cube]  = Class.fromRegex("""(\d+) (.+)""".r)
given lr: Read[List[Round]] = Split.splitBy("; ")       // имя нужно только
given lc: Read[List[Cube]]  = Split.splitBy(", ")       // чтобы разрешить коллизию
Три болезни: шум given, коллизии по типам, regex как клей.
1.2 Что хорошо в aoc_parse
Парсер локален, композиционален, тип выводится из парсера. Но теряются имена полей:
// было: 2024/01
parser!(lines(left:i32 " "+ right:i32 => (left, right)))
=> (left, right) — ручная сборка того, что должно выводиться автоматически.
1.3 Цель
Объединить вывод из типа (Scala) + локальность и композицию (Rust) + визуальное сходство шаблона со входом.
2. Архитектура: три слоя
┌─────────────────────────────────────────────────────────┐
│ Слой 0: Вывод из типа            type Input = List[Int] │  0 строк   ~60%
├─────────────────────────────────────────────────────────┤
│ Слой 1: Format-шаблон            derives Parse("...")   │  1 строка  ~35%
├─────────────────────────────────────────────────────────┤
│ Слой 2: Комбинаторы              p.sepBy(",").many      │  N строк    ~5%
└─────────────────────────────────────────────────────────┘
             ↓ escape hatch всегда доступен
        given Parse[A] = (s: String) => ...

Каждый слой — сахар над следующим. Слой 1 разворачивается макросом в слой 2; слой 2 — обычные значения first-class, как в классических комбинаторных библиотеках habr.com.
3. Слой 0 — вывод из типа
3.1 Лестница разделителей
Каждый уровень вложенности коллекции потребляет следующий по «силе» разделитель, реально присутствующий во входе:
"\n\n\n"  ≻  "\n\n"  ≻  "\n"  ≻  whitespace  ≻  ",""\n\n\n"≻"\n\n"≻"\n"≻whitespace≻","
Алгоритм для List[A] на входе s:
Найти сильнейший разделитель dd из лестницы, встречающийся в s.
Разбить по dd, отбросить пустые хвосты.
Рекурсивно применить Parse[A] к каждому куску (для него лестница продолжается с dd строго вниз).
Свойства, обязательные к соблюдению: детерминированность и объяснимость (--explain-parse печатает выбранную лестницу).
3.2 Встроенные типы-лексемы
Тип
Смысл
Пример входа

Int, Long, BigInt
число со знаком
-42

Word
\S+
COM

Rest
остаток строки/куска
anything here

Digits
строка цифр → List[Int]
987654 → List(9,8,7,6,5,4)

Bits
#/. → List[Boolean]
.##.

Grid[A]
прямоугольник
сетка символов

Blank
пустая строка (якорь)

3.3 Нулевые примеры
type Input = List[Int]        // 2019/01 — строки
type Input = Array[Int]       // 2019/02 — запятые (выведется автоматически)
type Input = List[List[Int]]  // строки × пробелы
type Input = List[(Int, Int)] // 2024/01
type Input = Grid[Char]
type Input = List[Digits]     // 2025/03a
4. Слой 1 — format-шаблоны
4.1 Грамматика шаблона
template  ::= item*
item      ::= literal | field | anchor | alt
field     ::= '$' ident                      // простое поле
            | '${' ident spec? '}'           // поле с уточнением
spec      ::= '%' sepLit                     // разделитель коллекции
            | '%' /regex/                    // разделитель-regex
            | '?'                            // Option
            | '{' n '}'                      // ровно n элементов
            | '*'                            // greedy/lazy маркер
anchor    ::= '$_'                           // распарсить и выбросить
            | '~'                            // \s*  (опциональные пробелы)
alt       ::= template '|' template          // альтернатива (для enum)
literal   ::= любой текст | '`' escaped '`'

Правила по умолчанию:
$field для коллекции без явного % → разделитель выводится из лестницы §3.1 в контексте окружающих литералов.
Пробел в шаблоне матчит \s+ (один или более), ~ матчит \s*.
Имена полей сверяются с именами конструктора на этапе компиляции.
4.2 Почему разделитель именно здесь (D2)
Рассмотренные и отвергнутые альтернативы:
Реализация
card.win.sum работает?
Макрос видит сепаратор?
Оверхед
Вердикт

opaque type %[A,S]
❌ нужен .value
✅
нет
отвергнуть

case class Sep(value, sep)
❌ нужен .value
✅
аллокация
отвергнуть

прозрачный type alias
✅
⚠️ хрупко к dealias
нет
запасной

${field % ' '} в шаблоне
✅
✅
нет
принято

@sep(" ") на поле
✅
✅
нет
принято (доп.)

List[A] @sep(",") на алиасе
✅
✅
нет
принято (доп.)

Обоснование: newtype в позиции поля заставляет платить эргономикой всего решения ради удобства одной строки парсинга. Это плохой обмен: после parse на руках должны оставаться обычные List/Set/Vector.
4.3 Пример
case class Cube(cnt: Int, color: String)      derives Parse("$cnt $color")
case class Round(cubes: List[Cube])           derives Parse("${cubes % ', '}")
case class Game(id: Int, rounds: List[Round]) derives Parse("Game $id: ${rounds % '; '}")
type Input = List[Game]
Каждая строка визуально совпадает со строкой входа. Пять given → три derives.
4.4 Enum и алфавиты
enum Dir derives Parse:            // литералы = имена кейсов: U|D|L|R
  case U, D, L, R
enum Cell derives Parse:           // явные символы
  case Wall  is '#'
  case Open  is '.'
  case Start is 'S'
4.5 Многострочные шаблоны
case class DecodeMap(from: Word, to: Word, maps: List[MapRecord]) derives Parse("""
  |$from-to-$to map:
  |$maps
""")
\n в шаблоне — обычный литерал. Никаких (?s), никакой борьбы с жадностью.
5. Слой 2 — комбинаторы
Value-level API, в который разворачивается слой 1 и к которому можно спуститься вручную. Модель — стандартная комбинаторная: парсер как функция String => Either[Error, (A, Rest)], комбинаторы как функции высшего порядка nuancesprog.ru, forpes.ru.
trait Parse[A]:
  def parse(in: Cursor): Result[A]
  def render(a: A): String          // D6: обратное направление
Комбинатор
Сигнатура

map / emap
Parse[A] => (A => B) => Parse[B]

sepBy(sep)
Parse[A] => Parse[List[A]]

lines / blocks
по \n / \n\n

many / many1
повтор doma.dev

opt
Parse[A] => Parse[Option[A]]

chunked(n)
резать на куски по n

grid(w, h)
прямоугольник

either(a, b)
альтернатива

parse"..."
интерполятор = слой 1 инлайном

val move  = parse"$Dir$Int".as[Move]
val wire  = move.sepBy(",")
given Parse[Input] = (wire, wire).sepBy("\n")
6. Scala 3: спецификация API
6.1 Точка входа
trait Parse[A]:
  def parse(c: Cursor): Result[A]
  def render(a: A): String
object Parse:
  inline def derived[A]: Parse[A] = ${ deriveImpl[A] }   // слой 0
  inline def apply[A](inline fmt: String): Parse[A]      // слой 1
Синтаксис derives Parse("...") в Scala 3 напрямую не поддерживается (deriving-клауза не принимает аргументов). Принятая форма — literal type:
case class Cube(cnt: Int, color: String) derives Parse
object Cube extends Fmt["$cnt $color"]
либо, что короче и рекомендуется как основной вариант:
@fmt("$cnt $color") case class Cube(cnt: Int, color: String) derives Parse
В тексте ниже используется сокращённая запись derives Parse("...") — это синтаксический сахар за @fmt(...) ... derives Parse, читайте её как таковую.
6.2 Реализация
Разбор шаблона: макрос на Expr[String]; шаблон обязан быть строковым литералом (иначе — ошибка компиляции с внятным текстом).
Связывание полей: Mirror.ProductOf[A] + MirroredElemLabels/MirroredElemTypes. Имена из шаблона сверяются с метками; опечатка $rounsd → ошибка компиляции со списком доступных полей. Это принципиальное преимущество перед fromRegex, где связь позиционная и молчаливая.
Аннотации полей (@sep) читаются через TypeRepr.of[A].typeSymbol.caseFields.map(_.annotations).
Enum: Mirror.SumOf + проверка, что все кейсы — синглтоны (иначе нужны шаблоны на каждый кейс через |).
Кэширование: сгенерированный парсер — val в companion, строится один раз.
Escape hatch: Parse[A] — SAM-интерфейс, поэтому given Parse[Lights] = s => Lights(...) работает как раньше.
Зависимости: только stdlib + scala.quoted. Никакого shapeless.
6.3 Диагностика (обязательная часть спеки)
Parse error at line 4, column 12:
  Game 3: 8 green, 6 blue, 20 red; 5 blue
             ^
  expected: Int  (field `Cube.cnt`, template "$cnt $color")
  got:      "green"
  hint: separator ', ' matched earlier than expected — check `${cubes % ', '}` in Round

Инвариант: сообщение всегда содержит (строка, колонка, ожидаемое поле, шаблон-источник). Ошибки парсинга в AoC случаются постоянно, поэтому это не «приятный бонус», а часть контракта.
7. Rust: спецификация API
7.1 Дизайн
aoc_parse остаётся слоем 2 — его parser! уже близок к идеалу. Сверху надстраивается derive-макрос с format-строкой, симметричной format!.
pub trait Parse: Sized {
    fn parse(input: &str) -> Result<Self, ParseError>;
    fn render(&self) -> String;
}
// слой 0: бланкетные impl'ы
impl Parse for i64 { ... }
impl<T: Parse> Parse for Vec<T> { ... }   // лестница разделителей §3.1
Типы-обёртки для управления уровнями (в Rust нет вывода «по контексту вложенности» так же свободно, как в Scala, поэтому явные алиасы):
type Lines<T>      = /* Vec<T>, split '\n'  */;
type Blocks<T>     = /* Vec<T>, split "\n\n" */;
type Sep<T, const S: char> = /* Vec<T> */;
type Digits        = Vec<u8>;
type Bits          = Vec<bool>;
type Grid<T>       = /* ... */;
Важно (D2): эти алиасы применяются к type Input, но не к полям структур — в полях всегда чистый Vec<T>, а разделитель задаётся в #[format]:
#[derive(Parse)]
#[format("Game {id}: {rounds:; }")]
struct Game { id: u32, rounds: Vec<Round> }
Спецификатор {field:sep} — по аналогии с {:>width$} в format!: после двоеточия идёт разделитель.
7.2 Реализация
syn + quote; format-строка парсится в compile-time в AST шаблона.
Имена в {...} сверяются с Fields::Named; несовпадение → compile_error! с подсказкой.
Кодоген раскрывается в вызовы aoc_parse::parser! — то есть derive не заменяет, а надстраивает существующую библиотеку; можно мигрировать по одному дню.
Для tuple-структур допускается позиционная форма {0}, {1}.
Нижний слой при желании реализуется поверх nom — классические many1, alt, tag, preceded покрывают всё нужное doma.dev, nuancesprog.ru.
render генерируется из того же шаблона → #[derive(Parse)] бесплатно даёт Display.
8. Полный перевод всех примеров
8.1 Year2019Day01 — список чисел
type Input = List[Int]
type Input = Lines<i64>;
Было: given Parser[Input] = Parser.ints → стало 0 строк.
8.2 Year2019Day02 — Intcode
type Input = Array[Int]
type Input = Sep<i64, ','>;
Разделитель , выводится лестницей §3.1: \n во входе нет.
8.3 Year2019Day03 — провода
enum Dir derives Parse:
  case U, D, L, R
case class Move(dir: Dir, len: Int) derives Parse("$dir$len")
type Wire  = List[Move]
type Input = (Wire, Wire)
given Parse[Wire]  = Parse[Move].sepBy(",")
given Parse[Input] = Parse[Wire].pair(sep = "\n")
#[derive(Parse)] enum Dir { U, D, L, R }
#[derive(Parse)]
#[format("{dir}{len}")]
struct Move { dir: Dir, len: i32 }
type Wire  = Sep<Move, ','>;
type Input = (Wire, Wire);   // Lines
Было: SegmentPattern + 3 given. Regex исчез полностью.
8.4 Year2019Day04 — диапазон
case class Input(from: Int, to: Int) derives Parse("$from-$to")
#[derive(Parse)]
#[format("{from}-{to}")]
struct Input { from: u32, to: u32 }
8.5 Year2019Day05/06 — орбиты
case class Orbit(center: Word, sat: Word) derives Parse("$center)$sat")
type Input = List[Orbit]
#[derive(Parse)]
#[format("{center}){sat}")]
struct Orbit { center: String, sat: String }
type Input = Lines<Orbit>;
) не нужно экранировать: это литерал шаблона, а не regex. Было Parser.splitAs[Input]("\\)").
8.6 Year2019Day07/08 — слои изображения
val (w, h) = (2, 2)
type Input = Vector[Grid[Int]]
given Parse[Input] = Digits.grid(w, h).many
const W: usize = 2;
const H: usize = 2;
type Input = Vec<Grid<u8>>;
// parser!(repeat(grid_of_digits(W, H)))
Было: ручной grouped(w*h).map(Grid.fromValues(...)).
8.7 Year2023Day02 — Cube Conundrum
case class Cube(cnt: Int, color: Word)        derives Parse("$cnt $color")
case class Round(cubes: List[Cube])           derives Parse("${cubes % ', '}")
case class Game(id: Int, rounds: List[Round]) derives Parse("Game $id: ${rounds % '; '}")
type Input = List[Game]
#[derive(Parse)] #[format("{cnt} {color}")]
struct Cube { cnt: u32, color: String }
#[derive(Parse)] #[format("{cubes:, }")]
struct Round { cubes: Vec<Cube> }
#[derive(Parse)] #[format("Game {id}: {rounds:; }")]
struct Game { id: u32, rounds: Vec<Round> }
type Input = Lines<Game>;
5 given → 3 строки. Тавтологический Read[Round] = fromRegex("(.+)") исчез. Коллизия List[Cube]/List[Round] исчезла вместе с глобальными given.
8.8 Year2023Day04 — Scratchcards
case class Card(id: Int, win: List[Int], you: List[Int])
  derives Parse("Card ~$id: $win | $you")
type Input = List[Card]
// использование — БЕЗ конверсий:
input.map(c => (c.win.toSet & c.you.toSet).size)
#[derive(Parse)]
#[format("Card {_:~}{id}: {win: } | {you: }")]
struct Card { id: u32, win: Vec<u32>, you: Vec<u32> }
type Input = Lines<Card>;
Два поля одного типа List[Int] с одним разделителем — раньше требовали именованных given и борьбы с приоритетами. Теперь это не проблема по построению: резолвинг идёт по шаблону, а не по типу. ~ съедает выравнивающие пробелы (Card 1:).
8.9 Year2023Day05 — Seeds / Almanac
case class MapRecord(dst: Long, src: Long, len: Long) derives Parse("$dst $src $len")
case class DecodeMap(from: Word, to: Word, maps: List[MapRecord]) derives Parse("""
  |$from-to-$to map:
  |$maps
""")
case class Input(seeds: List[Long], maps: List[DecodeMap]) derives Parse("""
  |seeds: $seeds
  |
  |${maps % '\n\n'}
""")
#[derive(Parse)] #[format("{dst} {src} {len}")]
struct MapRecord { dst: i64, src: i64, len: i64 }
#[derive(Parse)] #[format("{from}-to-{to} map:\n{maps:\n}")]
struct DecodeMap { from: String, to: String, maps: Vec<MapRecord> }
#[derive(Parse)] #[format("seeds: {seeds: }\n\n{maps:\n\n}")]
struct Input { seeds: Vec<i64>, maps: Vec<DecodeMap> }
Было: Tuple.fromRegex("""(?s)seeds: ([^\n]+)\n\n(.+)""".r) + fromRegex("""(?s)(.+)-to-(.+) map:\n(.+)""") + 4 вспомогательных given. Ушли (?s), ушла отладка жадности, появились имена вместо номеров групп.
8.10 Year2024Day01 — два списка
type Input = List[(Int, Int)]
// или сразу распакованный:
def solve(in: Input) = in.unzip
type Input = Lines<(i32, i32)>;
Было: parser!(lines(left:i32 " "+ right:i32 => (left, right))) + .unzip(). Пробельный разделитель выводится, => (left, right) не нужен.
8.11 Year2024Day05 — Print Queue
case class Input(rules: Set[(Int, Int)], prints: List[List[Int]])
  derives Parse("$rules\n\n$prints")
given Parse[(Int, Int)]  = parse"$Int|$Int"
given Parse[List[Int]]   = Parse[Int].sepBy(",")     // локально для prints
Компактнее — целиком в шаблоне, без вспомогательных given:
case class Rule(before: Int, after: Int) derives Parse("$before|$after")
case class Input(rules: Set[Rule], prints: List[List[Int]])
  derives Parse("${rules % '\n'}\n\n${prints % '\n'}")
#[derive(Parse, Hash, PartialEq, Eq)]
#[format("{before}|{after}")]
struct Rule { before: i32, after: i32 }
#[derive(Parse)]
#[format("{rules:\n}\n\n{prints:\n}")]
struct Input { rules: HashSet<Rule>, prints: Vec<Sep<i32, ','>> }
prints.head.sliding(2), rules.contains(...) работают сразу — это настоящие List/Set.
8.12 Year2024Day13 — Claw Machine
case class Pos(x: Long, y: Long)
given Parse[Pos] = parse"X$_$x, Y$_$y"      // $_ съедает '+' или '='
case class Claw(a: Pos, b: Pos, prize: Pos) derives Parse("""
  |Button A: $a
  |Button B: $b
  |Prize: $prize
""")
type Input = List[Claw]                      // блоки выводятся (\n\n сильнее \n)
#[derive(Parse)] #[format("X{_:[+=]}{x}, Y{_:[+=]}{y}")]
struct Pos { x: i64, y: i64 }
#[derive(Parse)]
#[format("Button A: {a}\nButton B: {b}\nPrize: {prize}")]
struct Claw { a: Pos, b: Pos, prize: Pos }
type Input = Blocks<Claw>;
Было: fromRegex(""".+: X[+|=](\d+), Y[+|=](\d+)""") — обратите внимание, в исходнике баг: [+|=] включает | в класс символов. Шаблон такую ошибку структурно не допускает.
8.13 Year2025Day03a — банки цифр
type Bank  = Digits
type Input = List[Bank]
type Input = Lines<Digits>;
Было: given Read[List[Int]] = _.map(_.asDigit).toList + Read.lines.
8.14 Year2025Day03b — диапазоны и ID
case class Range(from: Long, to: Long) derives Parse("$from-$to")
case class Input(ranges: List[Range], ids: List[Long]) derives Parse("$ranges\n\n$ids")
#[derive(Parse)] #[format("{from}-{to}")]
struct Range { from: i64, to: i64 }
#[derive(Parse)] #[format("{ranges:\n}\n\n{ids:\n}")]
struct Input { ranges: Vec<Range>, ids: Vec<i64> }
Было: 4 given, включая Read[FreshIDRange] = { case s"${L(l)}-${L(r)}" => l -> r } и две коллидирующие инстанции Read[List[...]].
8.15 Year2025Day10 — машины с лампами
type Group = List[Int]
case class Machine(lights: Bits, buttons: List[Group], jolt: Group)
  derives Parse("[$lights] ${buttons % ' '} {${jolt % ','}}")
type Input = List[Machine]
#[derive(Parse)]
#[format("[{lights}] {buttons: } {{{jolt:,}}}")]
struct Machine { lights: Bits, buttons: Vec<Sep<i32, ','>>, jolt: Vec<i32> }
type Input = Lines<Machine>;
Было: регэксп """\[((?:.|#)+)] (.+) \{((?:\d+,?)+)}""" + 5 given. Внутренние группы (0,2,3,4) — вложенная коллекция: внешний разделитель ' ', внутренний ',', оба явные и локальные.
9. Сводка выигрыша
Задача
Было (строк парсинга)
Стало
Regex убран

2019/01
1
0
—

2019/02
1
0
—

2019/03
4
3
✅

2019/04
1
1
—

2019/05
2
2
✅

2019/07
2
2
—

2023/02
5
3
✅

2023/04
3
1
✅

2023/05
7
3
✅

2024/01
3 (Rust)
1
—

2024/05
5
2
✅

2024/13
3
3
✅

2025/03a
2
1
—

2025/03b
4
2
✅

2025/10
6
2
✅

Среднее: 3.3 → 1.7 строки; regex устранён в 9 из 15 задач (во всех, где он был).
10. План реализации
Этап
Объём
Содержание

M1
~300 LoC
Parse[A], Cursor, Result, терминалы (Int,Long,Word,Rest,Digits,Bits), слой 2: sepBy,lines,blocks,many,opt,map

M2
~200 LoC
Слой 0: лестница разделителей, бланкетные given для List/Vector/Set/Array/Tuple, Grid

M3
~400 LoC
Слой 1: парсер шаблона (compile-time), макрос deriveImpl на Mirror.ProductOf, @fmt, @sep

M4
~150 LoC
Mirror.SumOf для enum, форма is '#', альтернативы |

M5
~200 LoC
Диагностика §6.3: позиции, ожидания, hint'ы

M6
~100 LoC
render + property-тест parse ∘ render == id

M7
—
Миграция архива задач, замер: ни одна задача не должна стать длиннее

Совместимость: старый Read[A] остаётся как given Conversion[Read[A], Parse[A]] — миграция по одному дню, big-bang не требуется.
Этап
Содержание

R1
Трейт Parse, бланкетные impl'ы для примитивов и Vec/HashSet/кортежей; алиасы Lines/Blocks/Sep/Digits/Bits/Grid

R2
aoc-parse-derive: proc-macro, разбор #[format("...")], сверка имён с Fields::Named

R3
Кодоген в aoc_parse::parser! (или в nom-комбинаторы many1/alt/tag/preceded doma.dev)

R4
#[derive(Parse)] для enum: unit-варианты по именам, #[format] на вариант

R5
Ошибки: ParseError с line/col/expected + compile_error! для битых шаблонов

R6
render → автоматический impl Display

Ключевое отличие от Scala-версии: вывод «по контексту» слабее (нет такого свободного implicit-резолвинга), поэтому уровни коллекций задаются явными алиасами Lines/Blocks/Sep. Это осознанный компромисс в пользу предсказуемости.
11. Открытые вопросы
Насколько агрессивна лестница §3.1? Риск: вход, где , встречается внутри строкового поля. Митигация: лестница применяется только к типам, у которых нет собственного шаблона.
derives Parse("...") vs @fmt(...) — финальный выбор синтаксиса зависит от того, насколько уродливо выглядит аннотация на многострочных шаблонах. Нужен прототип на M3.
Rust: {field: } с пробелом-разделителем — читается плохо. Альтернативы: {field:ws}, {field:/\s+/}.
Стриминг/производительность — для AoC нерелевантно (входы < 1 МБ), но Cursor спроектирован на срезах, а не на substring, чтобы не деградировать на day-23-подобных входах.
Итог
Синтаксис мечты — трёхслойный, и его главная идея умещается в одну фразу: тип говорит, что это за данные; шаблон говорит, как они записаны; после парсинга у вас на руках только обычные коллекции. Слой 0 убирает код там, где он не нужен вообще; слой 1 заменяет регэкспы и глобальные given на одну строку, визуально совпадающую со входом; слой 2 оставляет полную мощь комбинаторов для экзотики. Для Scala это Mirror + макрос без внешних зависимостей, для Rust — derive-надстройка над уже почти идеальным aoc_parse.
