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
    println!("{:?} -> {:?}", t.token, t.loc.src());
}
```

`LangLexer::new` accepts any `&dyn LangScript`, such as `MemoryLangScript` or `FileLangScript`.

## Files

| File                  | Content                                                                                 |
| --------------------- | --------------------------------------------------------------------------------------- |
| `lexer.rs`            | `LangLexer`: the lexing state machine and its `lexify()` entry point.                   |
| `tokens.rs`           | `LangToken` (token kinds), its helpers (`is_operation`, `has_properties`, ...) and `ScriptToken`.         |
| `chars_ranges.rs`     | Unicode code point ranges (digits, word characters) and the `is_in_range` helper.       |
| `chars_sequences.rs`  | Fixed character sequences: string togglers and the string template opener `&(`.        |

## How it works

The lexer moves a window `[start, end]` (`slice`) over the source:

1. `map()` tries to recognize the text in the window, given the previous token.
2. If it recognizes a token, the lexer emits it and moves `start` to `end`.
3. If not, it widens the window by one character and tries again.

Some rules read more characters ahead to consume a full token, such as `**`, `::`, numbers, words and comments.

When `lexify()` returns, `start` must equal the source length. If it doesn't, the lexer panics.

### State

- `literal` (`Room`): whether the lexer is inside a string, and how deep it is in nested string templates. Entering a string or a template moves one room deeper; an odd depth means inside a string.
- `blocks` (`Floors<usize>`): how many `(` are open on each template level (one floor per template). This lets the lexer tell a normal `)` from the `)` that closes a string template.

## Token mapping

### Whitespace and comments

Whitespace is skipped. Comments are skipped too and produce no tokens:

| Syntax         | Meaning                                         |
| -------------- | ----------------------------------------------- |
| `\| ... \|`    | Block comment, ends at the next `\|`.           |
| `\|\| ...`     | Line comment, ends at the end of the line.      |

### Symbols

| Source | Token                                                                           |
| ------ | ------------------------------------------------------------------------------- |
| `:`    | `VarDeclaration(false)`                                                         |
| `::`   | `VarDeclaration(true)` (constant)                                               |
| `=`    | `Equal`                                                                         |
| `!`    | `Negation`                                                                      |
| `&`    | `And`, or `StrTemplateBegin` when `&(` appears inside a string                  |
| `?`    | `Or`                                                                            |
| `+`    | `Plus`                                                                          |
| `-`    | `Minus`                                                                         |
| `*`    | `Multiply`                                                                      |
| `**`   | `Power`                                                                         |
| `/`    | `Divide`                                                                        |
| `//`   | `EuclDivide`                                                                    |
| `{` `}`| `ObjectOpen`, `ObjectClose`                                                     |
| `(` `)`| `BlockOpen`, `BlockClose`, or `StrTemplateEnd` when the `)` closes a template   |
| `,`    | `ArgSeparator`                                                                  |
| `.`    | `PropAccess`, or the start of a float (see [Numbers](#numbers))                 |
| `;`    | `Eoi` (End Of Instruction)                                                      |
| `@name`| `Scope` (one token covering `@` and the word)                                   |

### Words and keywords

A word starts with `A-Z`, `a-z` or `_`, followed by any of those characters or digits `0-9`.

These words become keywords:

| Word     | Token    |
| -------- | -------- |
| `fn`     | `Fn`     |
| `cs`     | `Cs`     |
| `kind`   | `Kind`   |
| `from`   | `From`   |
| `in`     | `In`     |
| `return` | `Return` |
| `pass`   | `Pass`   |
| `stop`   | `Stop`   |

Any other word becomes `Word`.

### Numbers

- `Integer`: one or more digits, such as `42`.
- `Float`: digits with exactly one `.` followed by at least one digit, such as `3.14` or `.5`.

A `.` right after a token that has properties (`Word`, `BlockClose`, `ObjectClose`, `Integer` or `Float`, see `LangToken::has_properties`) is always `PropAccess`. This is how `a.b`, `f().x`, `{...}.x` and `1.2.x` work.

A number stops at a second `.`, so `1.2.3` gives `Float(1.2)`, `PropAccess`, `Integer(3)`.

A `.` that is not followed by a digit makes the number malformed: `1.` becomes `Unmapped`.

### Strings and templates

`"` and `'` both open and close a string. They emit `CharToggler` and `StringToggle`.
The text between them is one `Literal` token.

- Escapes (`\x`) are kept as written in the literal. The lexer doesn't decode them.
- Inside a string, `&(` emits `StrTemplateBegin`. The lexer then reads normal code, which can include nested strings and parentheses, until the matching `)`. That `)` emits `StrTemplateEnd`, and the string continues.

Example: `"Hello &(name)!"` gives:

```text
CharToggler  Literal("Hello ")  StrTemplateBegin  Word(name)  StrTemplateEnd  Literal("!")  CharToggler
```

### Unmapped

Anything else becomes `Unmapped`, for example `<`, `>`, `#` or `1.`.

## Reserved tokens

`LangToken` defines these variants, but the lexer doesn't emit them yet:

`If`, `Else`, `Use`, `While`, `Until`, `Each`, `Xor`, `LowerThan`, `GreaterThan`, `CommentToggle`, `LineCommentTrigger`.

## Panics

The lexer is designed not to fail. It panics only when an internal rule is broken:

- A token's slice can't be turned into a `LangScriptSlice`.
- The final slice doesn't end exactly at the end of the source.
- A `Room` state assertion fails, for example on an unbalanced string or template state.

Any of these panics is a lexer bug.
