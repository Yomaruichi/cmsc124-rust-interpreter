# [TagaCode]

## Creators

- Brent Michael A. Mendoza (TheJuanderer)
- John Dave F. Valentin (Yomaruichi)

## Overview

TagaCode is a Filipino-themed programming language that is designed to make coding feel conversational. It blends standard programming language with Tagalog keywords and introduces 'chismis()', a unique visual runtime tracing tool to map variable dependencies and relationships during debugging.

## Host language and build

- Host language: Rust 1.98.0
- Version metadata: rust-toolchain.toml
- Build: `./build.sh`
- To build the executable, ensure Rust is installed and execute './build.sh' at the root directory using bash.

## Running it


| Command | What it does |
|---|---|
| `./run <file>` | [Executes a program. Available from Lab 4.] |
| `./run --tokenize <file>` | [Prints the token stream.] |
| `./run --parse <file>` | [Prints the parsed tree.] |
| `./run --eval <file>` | [Evaluates each expression and prints its value.] |
| `./run` | [Starts the REPL.] |

Exit codes:

- '0': Successful scan or execution
- '65': Lexical Analysis Error (e.g. unterminated string or unexpected characters)
- '70': Runttime Error

## File extension

`.po` - References to the Filipino courtesy when talking to an elder

## Lexical structure

### Keywords


| Keyword | Purpose |
|---|---|
| `itakda` | Declares a variable. |
| `tiyak` | Declares a constant value that cannot be changed. |
| `gawa` | Declares a function. |
| `kung` | Executes a block of code when a condition is true. |
| `kundi` | Executes a block of code when the preceding condition is false. |
| `habang` | Repeats a block of code while a condition is true. |
| `gawin` | Instructs the program to execute a block of code before evaluating conditions |
| `tuwing` | Repeat a block of code a predetermined number of times |
| `at` | Evaluates two or more condition and returns true when all conditions are met |
| `okaya` | Evaluates two or more condition and returns true when at least one condition is met |
| `tigil` | Stops the current loop. |
| `ituloy` | Skips the current iteration of a loop and proceeds to the next one. |
| `totoo` | Represents a true Boolean value. |
| `mali` | Represents a false Boolean value. |
| `wala` | A null value |
| `uri` | Defines a data type. |
| `isama` | Imports functionality from another module or file. |
| `ipakita` | Displays output to the console, used for printing. |
| `ipasok` | Reads input from the user. |
| `piliin` | Compares values against multiple options |
| `kapag` | An option |
| `edi` | Default option |
| `ibalik` | Returns a value from a function. |


### Operators


| Operator | Category | Operands | Associativity | Precedence |
|---|---|---|---|---|
| `=` | assignment | binary | right | 1 |
| `okaya` | logical | binary | left | 2 |
| `at` | logical | binary | left | 3 |
| `==` | comparison | binary | left | 4 |
| `!=` | comparison | binary | left | 4 |
| `<` | comparison | binary | left | 5 |
| `>` | comparison | binary | left | 5 |
| `<=` | comparison | binary | left | 5 |
| `>=` | comparison | binary | left | 5 |
| `+` | arithmetic | binary | left | 6 |
| `-` | arithmetic | binary | left | 6 |
| `*` | arithmetic | binary | left | 7 |
| `/` | arithmetic | binary | left | 7 |
| `%` | arithmetic | binary | left | 7 |
| `!` | logical | unary | right | 8 |
| `-` | arithmetic | unary | right | 8 |


### Literals


  | Kind | Syntax | Produces |
  |---|---|---|
  | number | '42', '3.14' | An integer or floating-point number value. |
  | string | '"hello"' | A string value containing a sequence of characters, escapes like '\n' and '\"' are supported. |
  | boolean | totoo, mali | A Boolean value representing true or false. |
  | nil | wala | A nil value representing the absence of a value. |


### Identifiers

- Start characters: ASCII letters (`a`-`z`, `A`-`Z`), `_`
- Continue characters: ASCII alphanumerics (`a`-`z`, `A`-`Z`, `0`-`9`), `_`
- Case-sensitive: yes, 'kumusta' and 'Kumusta' are different
- 

### Comments

- Line comments: `//`
- Block comments: `/* ... */`
- Nesting: Supported
- Harness note: comment_prefix in tests/lab*/manifest.json is set to the token above

## Whitespace and termination

- Whitespace significant: no (used only to separate lexemes)
- Statement terminator: semicolon ';'
- Block delimiters: curly braces `{` and `}`
- Grouping delimiters: parentheses `(` and `)`

## Token output format

```
Token(type= IDENTIFIER, lexeme= 'chismis', literal= null, line= 1)
```

Tokens are output one per line

- 'type' - Outputs the token type from the list from the different lexical keywords and operators
- 'lexeme' - The actual source text of the token
- 'literal' - Value or 'null' for tokens like keywords, operators, and identifiers
- 'line' - The line number the lexeme is scanned, it is the line it began on

## Grammar

The grammar below describes expressions only, the scope of Lab 2. Statements, declarations, and control flow are out of scope until later labs; `itakda`, `kung`, `habang`, and the rest of the keyword set exist in the scanner but aren't referenced by any rule here yet.

Rules are listed from loosest precedence (top) to tightest (bottom). Each rule delegates downward for its operands, which is what makes precedence a consequence of call order rather than something checked explicitly.

legend:
<name> -> abstraction/can be simplified further
x | y | z | ... -> can choose either of the 3 or ...n
[*message] -> not an actual label, but just a message


```
program → ( expression ";" )* EOF

```

`Parser::parse_program()` returns the `Program` root. Its `expressions` field contains each semicolon-terminated expression in source order; an empty file produces an empty list. `--parse` prints one expression tree per line.

```
expression → logic_or
logic_or → logic_and ( "okaya" logic_and )*
logic_and → equality ( "at" equality )*
equality → comparison ( ( "!=" | "==" ) comparison )*
comparison → term ( ( ">" | ">=" | "<" | "<=" ) term )*
term → factor ( ( "-" | "+" ) factor )*
factor → unary ( ( "/" | "*" | "%" ) unary )*
unary → ( "!" | "-" ) unary | primary
primary → NUMBER | STRING | "totoo" | "mali" | "wala" | "(" expression ")"
```

### Notes on deviations from the textbook grammar

- `at` / `okaya` (logical and/or) are included at the top of the grammar, above `equality`, following the usual placement `okaya` binds loosest, `at` binds tighter than `okaya` but looser than comparison and equality. So `a == b at c == d` parses as `(a == b) at (c == d)`. We chose not to delay adding them to the grammar as it might create grammar drift.
- `%` (modulo) is folded into `factor`, at the same precedence as `*` and `/`, left-associative with them. We treat it as a third multiplicative operator rather than giving it its own precedence level. We verified this directly: `10 - 6 % 4` parses as `(- 10 (% 6 4))`, so the modulo happens before the subtraction.
- Boolean and nil literals use our keywords directly `totoo` (true), `mali` (false), `wala` (nil), in place of Lox's `true` / `false` / `nil`.
- `,`, `{`, `}`, `uri` (type), and `gawa` (func) aren't referenced by any rule here. They're reserved in the scanner for later activities; blocks, function declarations, and argument lists aren't part of the expression grammar Lab 2 covers.

### Associativity

Every binary rule above is left-associative: each repetition in the `*` loop folds the previously built tree into the new left operand, so `1 - 2 - 3` parses as `(- (- 1 2) 3)`, not `(- 1 (- 2 3))`. The same fold pattern applies to `at` and `okaya` — `x at y at z` parses as `(at (at x y) z)`. We have no right-associative operators yet (no exponentiation, no assignment) if we add one later, this section gets a dedicated note, since it needs recursion instead of the fold shown above.

## Parse output format

```bash
(2 * 3) * 4;
```

output

```bash
(* (group (* 2.0 3.0)) 4.0)
```

- Groupings print as: `(group <expression>)`, e.g. `(* (group (+ 2.0 3.0)) 4.0)`.
- Numbers print as: (`2` prints as `2.0`)

## Semantics

### Values and types

TagaCode is dynamically typed. Runtime values are represented by Rust's `Value` enum:

| Variant | Rust representation | TagaCode examples |
|---|---|---|
| Number | `f64` | `42`, `3.14`, `.5`, `5.` |
| String | `String` | `"hello"`, `""` |
| Boolean | `bool` | `totoo`, `mali` |
| Nil | `Value::Nil`, with no stored payload | `wala` |

Integer-looking and decimal literals both produce `Number` values. Negative numbers are formed by applying unary minus to a number expression.

### Value printing

- Numbers use Rust's `f64::to_string()`: `5.0` prints as `5`, while `2.5` prints as `2.5`. Negative zero can print as `-0`.
- Booleans print as `true` or `false`, regardless of their source keywords.
- Nil prints as `nil`.
- Strings print their contents without surrounding quotes. Decoded newline escapes produce actual newlines.

Each evaluated expression is printed followed by a newline.

Runtime formatting is separate from token and AST formatting, where whole numbers retain `.0`.

### Truthiness

- Falsey values: `mali`, `wala`, numeric zero (including `-0.0`), and the empty string `""`.
- Truthy values: `totoo`, all nonzero numbers, and all nonempty strings. Whitespace-only strings such as `" "` are truthy; strings are not trimmed or parsed as numbers.
- Truthiness does not change a value's type or the strict equality rules.

### Operator semantics

Arithmetic uses operator-specific coercion rather than a universal type hierarchy.

| Operator | Accepted values | Behavior |
|---|---|---|
| `+` | Two numbers, or a string paired with a non-nil value | Concatenates if either operand is a string; otherwise requires two numbers. |
| `-`, `*`, `/`, `%` | Two numbers | Performs numeric arithmetic without coercion. |
| Unary `-` | Number | Negates the number; rejects every other type. |
| `=` | An identifier on the left, any value on the right | Stores the right value in the variable and returns that value. The variable must already be declared. |

- Booleans are not numbers: numeric arithmetic and ordering reject them with a runtime error (exit 70). String concatenation can still print a boolean.
- `wala` (nil) is rejected in all arithmetic, including string concatenation, with a runtime error (exit 70).
- String concatenation uses runtime printing: `"score: " + 2` produces `"score: 2"`, and `"ready: " + totoo` produces `"ready: true"`.
- Strings are not parsed as numbers: `"5" - 2` is a runtime error.
- Division and modulo by numeric zero are runtime errors (exit 70). A boolean divisor is rejected as the wrong type.
- Examples: `totoo + 2`, `totoo % 2`, and `-totoo` are runtime type errors. `"ready: " + totoo` produces `"ready: true"`.

### Evaluation order

Ordinary binary expressions evaluate the left operand first, then the right operand, before applying the operator's type checks and operation. Unary expressions evaluate their operand before applying the operator.

Logical `at` and `okaya` are exceptions: they evaluate the left operand first and evaluate the right operand only when needed to determine the result.

Expressions in a program are evaluated in source order. A runtime error stops the current expression and prevents later expressions in that file from running; output already produced remains.

Scanning and parsing finish before evaluation begins. A scanner or parser error therefore prevents all expressions in the file from being evaluated.

In the REPL, a reported error returns control to the prompt so another line can be entered.

### Comparison and equality

- `<`, `<=`, `>`, and `>=` require two numbers. Booleans, strings, and nil produce a runtime error (exit 70).
- `==` and `!=` accept all values without coercion. Values of different types are unequal; same-type values are compared directly. String equality is case-sensitive and compares contents; numbers use exact floating-point equality.
- `wala == wala` is `true`; `wala == mali`, `totoo == 1`, and `"3" == 3` are `false`. `!=` negates equality.
- All six operators return booleans. `3 > 2` is `true`; `totoo <= 1` is a runtime error, while `totoo == 1` remains `false`.
- Comparisons associate left to right rather than forming mathematical chains: `3 > 2 > 1` means `(3 > 2) > 1` and raises a runtime error because the intermediate result is a boolean. Use `3 > 2 at 2 > 1` for a range-style check.

### Logical operators

- `!value` returns the opposite of the value's truthiness; for example, `!0` and `!""` are `true`.
- `left at right` returns `false` without evaluating `right` when `left` is falsey; otherwise it evaluates `right` and returns its truthiness.
- `left okaya right` returns `true` without evaluating `right` when `left` is truthy; otherwise it evaluates `right` and returns its truthiness.
- All three operators accept every runtime type and return booleans, rather than returning an operand.
- Short-circuiting skips runtime work and errors: `0 at (1 / 0)` returns `false`, and `"yes" okaya (1 / 0)` returns `true`. Errors in operands that are evaluated still propagate normally. Both operands must still be syntactically valid.
- `!` binds tighter than `at`, which binds tighter than `okaya`.

### Scope and bindings

- Redeclaration in the same scope: [allowed]
- Uninitialized variable holds: [wala (prints as `nil`)]
- Shadowing: [a declaration inside a block hides an outer variable of the same name until the block ends]
- Undefined name: [or runtime error with exit 70]

### Control flow and functions

- Logical operators return booleans using the truthiness and short-circuit rules above.
- Dangling else binds to: [the nearest unmatched `kung]
- Closure capture of a loop variable: [shared]
- Function with no return statement produces: [`wala`]
- Arity mismatch: [`[line N] Runtime error: Expected X arguments but got Y.` with exit 70]

## Native functions


| Name | Arguments | Returns | Notes |
|---|---|---|---|
| 'chismis()' | 1 variable | string | Debugger feature, inspects and traces variable reference chain (e.g. a -> b) |
| 'ano(value)' | 1 value | string | Returns the type: `number`, `string`, `boolean`, `nil`, or `function`. |


## Errors and diagnostics

Message format:

```
[line 5] Error: Unterminated string.
```


| Failure | Exit code |
|---|---|
| Invalid input args | 64 |
| lexical error (unclosed string, unknown char) | 65 |
| syntax error | 65 |
| File IO failure | 66 |
| runtime error | 70 |


## Testing conventions



| Folder | Activity | Mode | Flag |
|---|---|---|---|
| tests/lab1 | Scanner | sidecar | `--tokenize` |
| tests/lab2 | Parser | sidecar | `--parse` |
| tests/lab3 | Evaluator | inline | `--eval` |
| tests/lab4 | Context | inline | none |
| tests/lab5 | Functions | inline | none |

Lab 3 tests use inline annotations:

- `// expect: <output>` checks evaluated output.
- `// expect runtime error: <message>` checks a diagnostic and exit code 70.
- `// expect error: <message>` checks rejection before execution and exit code 65.

Error expectations contain the message without its line-number prefix. Each runtime-error test has one error case per file because evaluation stops at the first runtime failure.

```
```
// Declaration and print
itakda msg = "hello";
ipakita msg; // expect: hello
```

```
// Chained assignment is right-associative and returns the value
itakda a = 0;
itakda b = 0;
ipakita a = b = 7; // expect: 7
ipakita a + b;     // expect: 14
```

```
// Reassignment, uninitialized variable, redeclaration with a new type
itakda x = 10;
ipakita x;            // expect: 10
x = x + 5;
ipakita x;            // expect: 15
itakda y;
ipakita y;            // expect: nil
itakda x = "changed";
ipakita x;            // expect: changed
```

```
// Bare expression statements print nothing
itakda x = 1;
x = 2;
x + 3;
// expect nothing
```

```
// Syntax errors (exit 65)
1 + 2 = 3; // expect error: Invalid assignment target.
```

```
itakda = 1; // expect error: Expect variable name.
```

```
ipakita 999;
itakda x = 1 // expect error: Expect ';' after variable declaration.
```

```
// Runtime errors (exit 70): one per file
missing = 1; // expect runtime error: Undefined variable 'missing'.
```

```
ipakita missing; // expect runtime error: Undefined variable 'missing'.
```
```

Run locally with:

```bash
curl -sSL https://raw.githubusercontent.com/WhiteLicorice/cmsc-124-harness/v1.1/run_tests.py -o run_tests.py
./build.sh
python3 run_tests.py tests/lab1
```

## Sample code

```
// variables and block scope
itakda pangalan = "labas";
{
    itakda pangalan = "loob";
    ipakita pangalan;
}
ipakita pangalan;

// loop and conditional
itakda bilang = 0;
habang (bilang < 3) {
    kung (bilang % 2 == 0) ipakita bilang + " ay even";
    kundi ipakita bilang + " ay odd";
    bilang = bilang + 1;
}

// function with a condition when to stop
gawa gumawaNgBilang() {
    itakda n = 0;
    gawa susunod() {
        n = n + 1;
        ibalik n;
    }
    ibalik susunod;
}
itakda tala = gumawaNgBilang();
ipakita tala();
ipakita tala();

// native functions
itakda a = 5;
itakda b = 10;
itakda c = a + b * 2;
ipakita ano(c);
ipakita tsismis(c);
```

Output:

```
// variables and block scope
loob
labas

// loop and conditional
0 ay even
1 ay odd
2 ay even

// function with a condition when to stop
1
2

// native functions
number
c = 25
Type: number
Last write line: 33
Expression: (+ a (* b 2.0))
Dependencies: a, b
```

## Design rationale

- The language is themed around the Filipino language to lower barriers for local learners and give the language a cultural identity, the inclusion of the function chismis() as a tracer fits the theme while offering a practical debugger tool.
-Strings are single-line. A multi-line string means one missing closing quote consumes every line after it, including valid code, and the real error is reported far from its cause. Ending the string at the newline confines the damage to one line, and the scanner resumes on the next. This also removes the heap of bugs that come with allowing these.
- Keywords are recognised after the whole word is scanned. `identifier()` consumes every letter, digit and underscore, then checks the table. That's why `kungoo` is one identifier and not `kung` + `oo`.
- Comments like `//` and `/* */` are borrowed from the C family because `/` already needs one character of lookahead for division. We made block comments nest, so commenting out code that already contains a block comment works.
- Errors don't stop the scan. Every error prints to stderr, sets `had_error`, and returns from the helper that found it, so the main loop carries on and one run reports every problem. `main` decides the exit code only after the whole file is scanned. The REPL ignores `had_error` so a bad line can't end the session.
- Token output format. `Token(type= X, lexeme= '...', literal= ..., line= N)`, one token per line. The lexeme is wrapped in single quotes so the empty EOF lexeme shows up as `''` and trailing whitespace can't hide.
- Assignment is an expression and right-associative, matching the C family, so `a = b = 7` works and `ipakita a = b = 7;` has a meaningful value to print.
- Undefined variables are runtime errors, not static errors. It keeps the language simple at this stage, since names are only looked up when the line actually runs, and it matches how the tests expect `missing = 1;` to fail with exit 70.
- Redeclaring with `itakda` is allowed and an uninitialized variable is `wala`. This keeps experimentation friendly (especially in the REPL, where re-running a declaration shouldn't be an error).

## Known limitations

- Negative numbers aren't literals. `-5` scans as `MINUS` then `NUMBER`; the parser has to combine them.
- Only three escapes: `\n`, `\"`, `\\`. No `\t`, `\r`, or unicode escapes. An unknown escape is reported as an error, but the string is still emitted.
- Errors carry a line number only, no column.
- The REPL scans each line in isolation. Line numbers always read 1, and a block comment can't span REPL lines.
- Error recovery resynchronizes only on `;`. After a syntax error the parser discards tokens through the next `;` and resumes, so multiple errors are reported per file. A missing `;` can therefore also swallow the following expression.


## Changelog


| Activity | What changed in the language |
|---|---|
| Lab 1 | Initial lexical grammar: single- and two-character operators, single-line strings with `\n` `\"` `\\` escapes, integer and decimal literals, identifiers, 22 Tagalog keywords, `//` and nested `/* */` comments, `--tokenize` flag and REPL. |
| Lab 2 | Expression grammar with seven precedence levels (`okaya`, `at`, equality, comparison, `+ -`, `* / %`, unary), all left-associative. Added the `%` operator, unary `!` and `-` (chainable), and parenthesized grouping. Literals are numbers, strings, `totoo`, `mali`, `wala`. A program is a sequence of expressions, each ending in `;`. Added the `--parse` flag, which prints each expression as a prefix tree, e.g. `(+ 2.0 (* 3.0 4.0))`; the REPL now prints parses. Syntax errors report line and expectation on stderr, exit 65, and recover at the next `;`. |
| Lab 3 | Added tree-walk expression evaluation using the runtime `Value` enum, numeric arithmetic with type checks, string concatenation, numeric comparisons, strict equality, truthiness, and short-circuit logical operators. Added `--eval`, the REPL now prints computed values and returns to the prompt after reported errors. Runtime failures report line numbers on stderr and exit 70 in file mode. Expanded inline evaluator tests and fixed malformed decimal scanning that could cause a Rust panic. |
| Lab 4 | Added statements and state: `ipakita`, variables with `itakda`, right-associative assignment `=`, and blocks with nested scopes and shadowing. Running `./run <file>` executes a program, printing only through `ipakita`. Added runtime errors for undefined variables and syntax error recovery inside blocks|
| Lab 5 | Added `kung`/`kundi`, `habang`, function declarations with `gawa`, calls, `ibalik`, closures, and functions as values. Added the native functions `ano()` and `tsismis()`|