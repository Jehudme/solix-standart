# `Console`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/Console.slx`

## Overview

`Console` is a static utility class providing terminal output, formatted printing (`printf`), colorized diagnostics (`error`, `warning`, `info`, `success`), standard input helpers, and basic ANSI/terminal control. All methods are `static` and delegate directly to native runtime bindings—no `Console` instance is constructed and there are no handles to close.

### Output, Null Safety & Buffering

- Text output methods (`print`, `println`, `error`, `warning`, `info`, `success`, `set_title`) silently ignore `null` strings and `String` objects whose `data` field is `null`.
- Output may be buffered by the runtime/OS stdout stream; call `Console::flush()` after prompts or progress updates that do not end in a newline.
- `print(IStringable)` calls `item.to_string()` and skips printing if either `item` or the returned `String` is `null`.

### Input & Encoding

- `read_line()` converts a `null` native return (such as EOF) into an empty `String("")` instead of returning `null`.
- Typed input helpers (`input_int`, `input_double`, `input_bool`) trim surrounding whitespace and throw `NumberFormatException` on empty or unrecognized input.

---

## Class `Console`

```solix
public class Console
```

---

## Basic & Newline Printing

### `print(...)`

Writes a value to standard output **without** appending a trailing newline.

| Overload | Behavior |
| :--- | :--- |
| `public static void print(string text)` | Wraps `text` in a `String` and prints its `char[]`. No-op if `text == null`. |
| `public static void print(String text)` | Prints `text.to_chars()`. No-op if `text == null \|\| text.data == null`. |
| `public static void print(char[] text)` | Prints raw `char[]`. No-op if `text == null`. |
| `public static void print(int32 value)` | Widens `value` to `int64` and prints it. |
| `public static void print(int64 value)` | Prints 64-bit signed integer. |
| `public static void print(float64 value)` | Prints 64-bit floating-point value. |
| `public static void print(bool value)` | Prints boolean value. |
| `public static void print(char character)` | Prints a single character. |
| `public static void print(IStringable item)` | Calls `item.to_string()` and prints it. No-op if `item == null` or `to_string()` returns `null`. |

### `println(...)`

Writes a value (or nothing for the zero-argument overload) followed by a newline.

| Overload | Behavior |
| :--- | :--- |
| `public static void println()` | Prints a newline only. |
| `public static void println(string text)` | Calls `print(text)` then newline. |
| `public static void println(String text)` | Calls `print(text)` then newline. |
| `public static void println(char[] text)` | Calls `print(text)` then newline. |
| `public static void println(int32 value)` | Calls `print(value)` then newline. |
| `public static void println(int64 value)` | Calls `print(value)` then newline. |
| `public static void println(float64 value)` | Calls `print(value)` then newline. |
| `public static void println(bool value)` | Calls `print(value)` then newline. |
| `public static void println(char character)` | Calls `print(character)` then newline. |
| `public static void println(IStringable item)` | Calls `print(item)` then newline. |

---

## Formatted Printing

### `printf<args...>(string format_template, args...)`
### `printf<args...>(String format_template, args...)`

```solix
public static void printf<args...>(string format_template, args...)
public static void printf<args...>(String format_template, args...)
```

Converts each variadic argument using `String::from_any(...)`, formats the result with `String::format_array(template, arguments_array)`, and prints it via `Console::print(...)`.

- **Parameters:**
  - `format_template` — Format template string. If `null`, returns immediately without printing.
  - `args...` — Variadic arguments formatted via `String::from_any`.

> [!NOTE]
> `printf` does **not** append a newline automatically; include `\n` in `format_template` when you want a line break.

---

## Diagnostics (Colorized)

Each diagnostic helper has both `string` and `String` overloads and delegates to a colorized native binding. All silently no-op if `message == null` (or `message.data == null` for `String`).

| Method | Overloads | Purpose |
| :--- | :--- | :--- |
| `error` | `string message`, `String message` | Writes an error diagnostic message via `native_error_string`. |
| `warning` | `string message`, `String message` | Writes a warning diagnostic message via `native_warning_string`. |
| `info` | `string message`, `String message` | Writes an informational diagnostic message via `native_info_string`. |
| `success` | `string message`, `String message` | Writes a success diagnostic message via `native_success_string`. |

---

## Input Methods

### `read_line()`

```solix
public static String read_line()
```

Reads a line of text from standard input.

- **Returns:** The entered line as a `String`. Returns an empty `String("")` if the native call returns `null` (e.g., EOF).

### `read_char()`

```solix
public static char read_char()
```

Reads a single character from standard input via `native_read_char()`.

### `input_int()`

```solix
public static int32 input_int()
```

Calls `read_line().trim()` and parses it with `to_int32()`.

- **Returns:** Parsed 32-bit integer.
- **Throws:** `NumberFormatException` if the trimmed line is empty or not a valid `int32`.

### `input_double()`

```solix
public static float64 input_double()
```

Calls `read_line().trim()` and parses it with `to_float64()`.

- **Returns:** Parsed 64-bit floating-point number.
- **Throws:** `NumberFormatException` if the trimmed line is empty or not a valid `float64`.

### `input_bool()`

```solix
public static bool input_bool()
```

Calls `read_line().trim().to_lower()` and matches exact tokens:
- Returns `true` for `"true"` or `"1"`.
- Returns `false` for `"false"` or `"0"`.
- **Throws:** `NumberFormatException` for any other input (including empty input or `"yes"`/`"no"`).

---

## Terminal Control

### `clear()`

```solix
public static void clear()
```

Clears the terminal screen via `native_clear()`.

### `flush()`

```solix
public static void flush()
```

Flushes pending console output via `native_flush()`.

### `set_color(ConsoleColor color)`

```solix
public static void set_color(ConsoleColor color)
```

Sets the foreground terminal color using [`ConsoleColor`](Enums.md#enum-consolecolor) (cast directly to `int32`).

### `reset_color()`

```solix
public static void reset_color()
```

Resets terminal color styling back to default.

### `set_cursor_position(int32 row, int32 col)`

```solix
public static void set_cursor_position(int32 row, int32 col)
```

Moves the terminal cursor to `(row, col)` via `native_set_cursor_position`.

### `set_title(string title_text)`
### `set_title(String title_text)`

```solix
public static void set_title(string title_text)
public static void set_title(String title_text)
```

Updates the terminal window title. No-op if `title_text == null` (or `title_text.data == null` for `String`).

> [!TIP]
> When prompting for inline input, call `Console::print("Name: ")` followed by `Console::flush()` before `Console::read_line()` so the prompt appears immediately on buffered terminals.

---

## Usage Example

```solix
import solix.io.Console;
import solix.io.ConsoleColor;
import solix.core.String;

Console::set_title("Solix Demo");
Console::print("Enter your age: ");
Console::flush();

int32 age = Console::input_int();
Console::set_color(ConsoleColor.CYAN);
Console::printf("Next year you will be {}.\n", age + 1);
Console::reset_color();
Console::success("Done.");
```
