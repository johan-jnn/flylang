# Flylang Lexer

The lexer turns the source of a Flylang script into a flat list of tokens (`ScriptToken`).
Each token has a kind (`LangToken`) and its location in the script (`LangScriptSlice`).

The lexer won't raise any error (it might panic, but this should be considered as a bug).
Anything it can't recognize becomes a `LangToken::Unmapped` token, and the parser reports it.

## Usage

```rust
use crate::lexer::lexer::LangLexer;
use crate::utils::script::vendors::memory::MemoryLangScript;

let script = MemoryLangScript::from("x : 1 + 2;");
let tokens = LangLexer::new(&script).lexify();

for t in &tokens {
    println!("{:?} -> {:?}", t.token, t.loc.content());
}
```

`LangLexer::new` accepts any `&dyn LangScript`, such as `MemoryLangScript` or `FileLangScript`.

## Files

| File                 | Content                                                                                                        |
| -------------------- | -------------------------------------------------------------------------------------------------------------- |
| `lexer.rs`           | `LangLexer`: the lexing state machine and its `lexify()` entry point.                                          |
| `tokens.rs`          | `LangToken` (token kinds), its helpers (`is_operation`, `is_number`, `has_properties`, ...) and `ScriptToken`. |
| `chars_ranges.rs`    | Unicode code point ranges (digits, word characters) and the `is_in_range` helper.                              |
| `chars_sequences.rs` | Fixed character sequences: string togglers and the string template opener `&(`.                                |

## How it works

The lexer moves a window `[start, end]` (`slice`) over the source:

1. `map()` tries to recognize the text in the window, given the previous token.
2. If it recognizes a token, the lexer emits it and moves `start` to `end`.
3. If not, it widens the window by one character and tries again.

Indexes count characters, not bytes, so the source can contain any UTF-8 text.

Some rules read more characters ahead to consume a full token, such as `**`, `::`, `<=`, numbers, words and comments.

When `lexify()` returns, `start` must equal the source length. If it doesn't, the lexer panics.

### State

- `literal` (`Room`): whether the lexer is inside a string, and how deeply strings and templates are nested. Entering a string or a template moves one room deeper. An odd depth means the lexer is inside a string.
- `blocks` (`Floors<(usize, bool)>`): one floor for the root code, plus one floor for each open string template (`&(`) or modifier (`#(`). Each floor keeps:
  - the number of `(` open on that floor,
  - whether a modifier opened the floor.

  When a `)` arrives and no `(` is open on the current floor, it closes what opened the floor: `ModifierEnd` for a modifier, `StrTemplateEnd` for a template. This lets templates and modifiers nest inside each other (see `tests/nesting.fly`).

## Token mapping

### Whitespace and comments

Whitespace (any Unicode whitespace character) is skipped, a whole run at a time. Comments are skipped too and produce no tokens:

| Syntax      | Meaning                                    |
| ----------- | ------------------------------------------ |
| `\| ... \|` | Block comment, ends at the next `\|`.      |
| `\|\| ...`  | Line comment, ends at the end of the line. |

### Symbols

| Source   | Token                                                                                      |
| -------- | ------------------------------------------------------------------------------------------ |
| `:`      | `VarDeclaration(false)`                                                                    |
| `::`     | `VarDeclaration(true)` (constant)                                                          |
| `=`      | `Equal`                                                                                    |
| `<` `<=` | `Lower(false)`, `Lower(true)` (`true` means "or equal")                                    |
| `>` `>=` | `Higher(false)`, `Higher(true)` (`true` means "or equal")                                  |
| `!`      | `Negation`                                                                                 |
| `&`      | `And`, or `StrTemplateBegin` when `&(` appears inside a string                             |
| `?`      | `Or`                                                                                       |
| `~`      | `Xor`                                                                                      |
| `+`      | `Plus`                                                                                     |
| `-`      | `Minus`                                                                                    |
| `*`      | `Multiply`                                                                                 |
| `**`     | `Power`                                                                                    |
| `/`      | `Divide`                                                                                   |
| `//`     | `EuclDivide`                                                                               |
| `%`      | `Modulo`                                                                                   |
| `{` `}`  | `ObjectOpen`, `ObjectClose`                                                                |
| `(`      | `BlockOpen`                                                                                |
| `)`      | `BlockClose`, or `StrTemplateEnd` / `ModifierEnd` when it closes a template or a modifier  |
| `#(`     | `ModifierBegin` (see [Modifiers](#modifiers))                                              |
| `,`      | `ArgSeparator`                                                                             |
| `.`      | `PropAccess`, or the start of a float (see [Numbers](#numbers))                            |
| `;`      | `Eoi` (End Of Instruction)                                                                 |
| `@name`  | `Scope` (one token covering `@` and the word). A `@` not followed by a word is `Unmapped`. |

### Words and keywords

A word starts with `A-Z`, `a-z`, `_` or any character from U+00A1 upward, such as accented letters. The following characters can also be digits `0-9`.

These words become keywords:

| Word     | Token    |
| -------- | -------- |
| `fn`     | `Fn`     |
| `cs`     | `Cs`     |
| `kind`   | `Kind`   |
| `use`    | `Use`    |
| `from`   | `From`   |
| `in`     | `In`     |
| `if`     | `If`     |
| `else`   | `Else`   |
| `while`  | `While`  |
| `until`  | `Until`  |
| `each`   | `Each`   |
| `return` | `Return` |
| `pass`   | `Pass`   |
| `stop`   | `Stop`   |

These words become values:

| Word          | Token   |
| ------------- | ------- |
| `true`, `yes` | `True`  |
| `false`, `no` | `False` |
| `nil`         | `Nil`   |

Any other word becomes `Word`. A keyword or a value must match the whole word: `trueish` and `yesno` are `Word`.

### Numbers

- `Integer`: one or more digits, such as `42`.
- `Float`: digits with exactly one `.` followed by at least one digit, such as `3.14` or `.5`.

A `.` right after a token that has properties (`Word`, `BlockClose`, `ObjectClose`, `Integer` or `Float`, see `LangToken::has_properties`) is always `PropAccess`. This is how `a.b`, `f().x`, `{...}.x` and `1.2.x` work.

A number stops at a second `.`, so `1.2.3` gives `Float(1.2)`, `PropAccess`, `Integer(3)`.

A `.` that is not followed by a digit makes the number malformed: `1.` becomes `Unmapped`.

### Strings and templates

`"` and `'` both open and close a string. `"` emits `StringToggle`, and `'` emits `CharToggler`.
The text between them is one `Literal` token.

- Escapes (`\x`) are kept as written in the literal. The lexer doesn't decode them.
- Inside a string, `&(` emits `StrTemplateBegin`, even at the very start of the string. The lexer then reads normal code until the matching `)`. That code can include nested strings, parentheses and modifiers. The matching `)` emits `StrTemplateEnd`, and the string continues.

Example: `"Hello &(name)!"` gives:

```text
StringToggle  Literal("Hello ")  StrTemplateBegin  Word(name)  StrTemplateEnd  Literal("!")  StringToggle
```

### Modifiers

`#(` emits `ModifierBegin` and opens a new floor. The modifier list ends at the matching `)`, which emits `ModifierEnd`. Parentheses, templates and other modifiers can appear inside.

Example: `#(log("&(x)"), f)` gives:

```text
ModifierBegin  Word(log)  BlockOpen  StringToggle  StrTemplateBegin  Word(x)  StrTemplateEnd
StringToggle  BlockClose  ArgSeparator  Word(f)  ModifierEnd
```

A `#` that isn't followed by `(` becomes `Unmapped`.

### Unmapped

Anything else becomes `Unmapped`, for example `$`, a lone `#`, a lone `@` or `1.`.

## Tests

- `tests/script.fly`: an example script that covers the documented syntax.
- `tests/nesting.fly`: nesting cases for templates, modifiers and parentheses. Each case comes with a comment that gives the expected tokens.

`tests/main.rs` lexes one of these files (currently `nesting.fly`) and prints the tokens. It doesn't compare them with the expected ones.

## Panics

The lexer is designed not to fail. It panics only when an internal rule is broken:

- A token's slice can't be turned into a `LangScriptSlice`.
- The final slice doesn't end exactly at the end of the source.
- A `Room` state assertion fails, for example on an unbalanced string or template state.

Any of these panics is a lexer bug.
