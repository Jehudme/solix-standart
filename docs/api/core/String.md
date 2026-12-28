# `String`

> [!NOTE]
> Package: `solix.core` · Source: `src/core/String.slx` · Native bridge: `natives/solixlib_native/src/string_prim.rs`

## Overview

`String` is the immutable boxed string class in `solix.core`. It wraps a raw `string` field (`data`) and exposes a rich API for inspection, Unicode-aware searching, slicing, trimming, case conversion, replacing, padding, splitting, joining, `std::format`-style templating, numeric parsing, UTF-8 byte encoding/decoding, hashing, ordering, and operator overloads.

Because `String` implements `IStringable`, `IHashable`, `IEquatable<String>`, `IComparable<String>`, and `ICloneable<String>`, it can be used directly as a key in `HashMap`/`TreeMap` and passed to generic formatting utilities.

### Ownership, Performance & Alternatives

- **Raw `string` vs `String`:** Use raw `string` for simple literals and zero-wrapper storage. Use boxed `String` when calling methods, comparing lexicographically, or interacting with generic collections and interfaces.
- **Immutability:** Every transformation method (`to_upper`, `replace`, `trim`, `substring`, `operator+`, etc.) returns a new `String` (or `this` as a fast path for no-ops).
- **Repeated concatenation:** Avoid concatenating `String` in a loop (`s = s + chunk`), which allocates on every iteration (`O(n²)`). Use [`StringBuilder`](StringBuilder.md) instead (`O(n)` amortized).
- **UTF-8 caveat:** Several methods operate on `char[]` (Unicode scalar values via `to_chars()`), while others index `this.data` directly. See the warning callout below before working with multi-byte non-ASCII text.

> [!WARNING]
> **Mixed indexing units for non-ASCII UTF-8 text:**
> - `native_index_of`, `native_last_index_of`, `substring`, `slice`, `split`, `reverse`, and `index_of(char)` / `last_index_of(char)` operate on **Unicode scalar values** (`char` code points).
> - `length()`, `is_blank()`, `char_at(index)`, `trim()`, `trim_start()`, `trim_end()`, `starts_with()`, `ends_with()`, `hash_code()`, `compare_to()`, `repeat()`, `pad_left()`, and `pad_right()` access `this.data.length` / `this.data[i]` directly.
> - `trim*` and `is_blank()` only treat ASCII `' '`, `'\t'`, `'\n'`, `'\r'` as whitespace (via `Primitives::is_whitespace`).
> - `public string data` is mutable and public—avoid overwriting it, especially if the `String` is used as a map key.

## Declaration

```solix
public class String implements IStringable, IHashable, IEquatable<String>, IComparable<String>, ICloneable<String>
```

## Public Fields

| Field | Type | Description |
| :--- | :--- | :--- |
| `data` | `string` | Underlying raw string storage. Constructors always initialize this to a non-null `string` (defaulting `null` inputs to `""`). |

## Constructors

| Constructor | Behavior & Exceptions |
| :--- | :--- |
| `String()` | Creates an empty string (`""`). |
| `String(string text)` | Wraps a raw `string`; substitutes `""` if `text == null`. |
| `String(String other)` | Copies `other.data`; substitutes `""` if `other == null` or `other.data == null`. |
| `String(char[] characters)` | Builds a string from a character array; returns `""` if `null` or empty. |
| `String(char[] characters, int32 offset, int32 count)` | Builds a string from a sub-slice of `characters`. **Throws** [`ArgumentNullException`](Exceptions.md#argumentnullexception) if `characters == null`, or `IndexOutOfBoundsException` if `offset < 0`, `count < 0`, `offset > characters.length`, or `count > characters.length - offset`. |
| `String(int32 value)` | Formats signed 32-bit integer in base 10. |
| `String(int64 value)` | Formats signed 64-bit integer in base 10. |
| `String(float64 value)` | Formats `float64` with **fixed 6 decimal places** (`{value:.6}`). |
| `String(bool value)` | Formats as `"true"` or `"false"`. |
| `String(char character)` | Creates a single-character string. |

## Length, Emptiness & Character Access

- **`int32 length()`** — Returns `this.data.length`.
- **`bool is_empty()`** — Returns `true` if `this.data.length == 0`.
- **`bool is_blank()`** — Returns `true` if empty or if every character satisfies `Primitives::is_whitespace` (`' '`, `'\t'`, `'\n'`, `'\r'`).
- **`char char_at(int32 index)`** — Returns the character at zero-based `index`. **Throws** `IndexOutOfBoundsException` if `index < 0 || index >= this.data.length`.

## Slicing, Case & Trimming

- **`String substring(int32 start_index)`** — Returns the substring from `start_index` (inclusive) to the end of the `char[]` view. **Throws** `IndexOutOfBoundsException` if out of range.
- **`String substring(int32 start_index, int32 count)`** — Returns `count` characters starting at `start_index`. **Throws** `IndexOutOfBoundsException` if `start_index < 0`, `count < 0`, `start_index > char_len`, or `count > char_len - start_index`.
- **`String slice(int32 start_index, int32 end_index)`** — Safe, clamping slice over `[start_index, end_index)`: clamps `start_index < 0` to `0`, clamps `end_index > char_len` to `char_len`, and returns `""` when `start_index >= end_index`. Never throws.
- **`String to_upper()`** — Returns a new `String` converted to uppercase using Unicode-aware case mapping (`str::to_uppercase`).
- **`String to_lower()`** — Returns a new `String` converted to lowercase using Unicode-aware case mapping (`str::to_lowercase`).
- **`String trim()`** — Removes leading and trailing ASCII whitespace (`' '`, `'\t'`, `'\n'`, `'\r'`).
- **`String trim_start()`** — Removes leading ASCII whitespace only.
- **`String trim_end()`** — Removes trailing ASCII whitespace only.

> [!NOTE]
> `trim()`, `trim_start()`, and `trim_end()` compute indices using `this.data.length` and `this.data[i]`, then delegate to `slice(start_index, end_index)` which indexes Unicode `char` code points. For non-ASCII strings with leading/trailing whitespace, indices can diverge if `this.data.length` measures UTF-8 bytes.

## Searching & Matching

All prefix, suffix, containment, and index methods safely return `false` or `-1` when given a `null` argument.

- **`bool starts_with(String prefix)`** / **`bool starts_with(string prefix)`** — Returns `true` if this string begins with `prefix`. Returns `false` if `prefix == null` or longer than `this.data`.
- **`bool ends_with(String suffix)`** / **`bool ends_with(string suffix)`** — Returns `true` if this string ends with `suffix`. Returns `false` if `suffix == null` or longer than `this.data`.
- **`bool contains(String needle)`** / **`bool contains(string needle)`** — Returns `true` if `needle` appears anywhere in this string. Returns `false` if `needle == null`.
- **`int32 index_of(String needle)`** / **`int32 index_of(string needle)`** — Returns the zero-based Unicode scalar index of the first occurrence of `needle`, or `-1` if absent or `null`.
- **`int32 index_of(String needle, int32 start_index)`** / **`int32 index_of(string needle, int32 start_index)`** — Searches starting at `start_index` (negative values clamp to `0`). Returns `char_len` if `needle` is empty and `start_index == char_len`; `-1` if `start_index > char_len` or not found.
- **`int32 index_of(char needle)`** / **`int32 index_of(char needle, int32 start_index)`** — Finds the first occurrence of `needle` at or after `start_index` (negative values clamp to `0`), or `-1`.
- **`int32 last_index_of(char needle)`** — Finds the last occurrence of `needle`, or `-1`.
- **`int32 last_index_of(String needle)`** / **`int32 last_index_of(string needle)`** — Returns the Unicode scalar index of the last occurrence of `needle`, or `-1` if absent or `null`.
- **`int32 count(String needle)`** — Counts non-overlapping occurrences of `needle`. Returns `0` if `needle == null`, `needle` is empty, or `this` is empty.

## Replacing, Repeating, Padding & Reversing

- **`String replace(String old_token, String new_token)`** / **`String replace(string old_token, string new_token)`** — Replaces all non-overlapping occurrences of `old_token` with `new_token`. Returns `this` if either argument is `null`. If `old_token` is empty, the native implementation returns the original string unchanged.
- **`String replace_first(String old_token, String new_token)`** — Replaces only the first occurrence of `old_token`. Returns `this` if either argument is `null`, `old_token` is empty, or `old_token` is not found.
- **`String repeat(int32 repetitions)`** — Repeats this string `repetitions` times. Returns `""` if `repetitions <= 0`, and `this` if `repetitions == 1`. Does not guard `this.data.length * repetitions` against 32-bit overflow.
- **`String pad_left(int32 total_width, char pad_char)`** — Prepends `pad_char` until `length()` reaches `total_width`. Returns `this` unchanged if already `>= total_width`.
- **`String pad_right(int32 total_width, char pad_char)`** — Appends `pad_char` until `length()` reaches `total_width`. Returns `this` unchanged if already `>= total_width`.
- **`String reverse()`** — Reverses the string by Unicode scalar values (`char[]`). Returns `this` if length `<= 1`.

## Splitting & Joining

- **`String[] split(char delimiter)`** — Splits this string on every occurrence of `delimiter`. Preserves empty segments (e.g., `"".split(',')` returns a 1-element array containing `""`, and `"a,,b".split(',')` returns `["a", "", "b"]`).
- **`String[] lines()`** — Equivalent to `this.split('\n')`. Does **not** strip trailing `'\r'` on CRLF (`\r\n`) inputs; call `trim_end()` if needed.
- **`static String join(String delimiter, String[] elements)`** — Concatenates all elements separated by `delimiter`. Returns `""` if `elements` is `null` or empty. Safely skips `null` elements and omits the separator when `delimiter == null`.

## Formatting

Solix provides a `std::format`-style templating engine using `{...}` placeholders (`{{` and `}}` escape literal braces):

```text
{[arg_index][:[fill]align][sign][#][0][width][.precision][type]]}
```

- **Alignment:** `<` (left, default), `>` (right), `^` (center) with optional single-char `fill` (default `' '`).
- **Sign:** `+`, `-`, or `' '` (space for non-negative numbers).
- **Alternate `#`:** Adds `0x`/`0X`/`0b`/`0o` prefixes for radix types.
- **Zero-pad `0`:** Zero-pads numeric output to `width`.
- **Types:** `d`/`i` (decimal), `x`/`X` (hex), `b` (binary), `o` (octal), `f`/`F` (fixed float, default precision 6), `e`/`E` (scientific), `s` (string; `.precision` truncates chars).
- **Missing argument indices** expand to `""`; **malformed placeholders/specifiers** fail with error `[E0331]`.

| Method | Description |
| :--- | :--- |
| `static String format_array(String format_string, String[] arguments)` | Formats `format_string` using pre-converted `String[]` arguments. Returns `""` if `format_string == null`, or `format_string` unchanged if `arguments == null`. Replaces `null` elements in `arguments` with `""`. |
| `static String format<args...>(string format_string, args... arguments)` | Variadic formatter for raw `string` templates. Converts each argument via `String::from_any`. |
| `static String format<args...>(String format_string, args... arguments)` | Variadic formatter for boxed `String` templates. Converts each argument via `String::from_any`. |

## Conversion & Parsing

### Formatting Values to `String`

- **`static String from_int32(int32 value)`** — Equivalent to `new String(value)`.
- **`static String from_int64(int64 value)`** — Equivalent to `new String(value)`.
- **`static String from_float64(float64 value)`** — Equivalent to `new String(value)` (6 decimal places).
- **`static String from_bool(bool value)`** — Returns `"true"` or `"false"`.
- **`static String from_any<T>(T value)`** — Returns `"null"` if `value == null`; calls `((IStringable)value).to_string()` if `value` implements `IStringable`; otherwise falls back to `new String("" + value)`.

### Parsing `String` to Primitives

| Method | Behavior & Exceptions |
| :--- | :--- |
| `int32 to_int32()` | Delegates to `String::parse_int(this)`. **Throws** [`NumberFormatException`](Exceptions.md#numberformatexception). |
| `int64 to_int64()` | Trims whitespace and parses as signed 64-bit decimal integer. **Throws** [`NumberFormatException`](Exceptions.md#numberformatexception) on failure or overflow. |
| `float64 to_float64()` | Delegates to `String::parse_double(this)`. **Throws** [`NumberFormatException`](Exceptions.md#numberformatexception). |
| `bool to_bool()` | Delegates to `String::parse_bool(this)`. Never throws. |
| `static int32 parse_int(String text)` | Trims whitespace, parses as `int64`, and verifies it fits in `[-2147483648, 2147483647]`. **Throws** [`NumberFormatException`](Exceptions.md#numberformatexception) if `text == null`, invalid syntax, or out of 32-bit signed range. |
| `static float64 parse_double(String text)` | Trims whitespace and parses as IEEE-754 `float64` (accepts scientific notation, `"NaN"`, `"inf"`, `"-inf"`). **Throws** [`NumberFormatException`](Exceptions.md#numberformatexception) if `text == null` or invalid. |
| `static bool parse_bool(String text)` | Returns `true` **only** for exact matches `"true"`, `"True"`, or `"1"`. Returns `false` for `null`, `"TRUE"`, `"yes"`, `"false"`, and all other inputs. |

## Raw Character & UTF-8 Byte Conversions

- **`char[] to_chars()`** — Decodes this string into an array of Unicode scalar `char` values.
- **`int8[] to_utf8_bytes()`** — Encodes this string as a signed `int8[]` array of UTF-8 bytes.
- **`static String from_utf8_bytes(int8[] raw_bytes)`** — Decodes UTF-8 bytes into a `String`. Returns `""` if `raw_bytes == null` or empty. Invalid UTF-8 sequences are replaced lossily with U+FFFD (``) rather than throwing.
- **`static String from_utf8_bytes(int8[] raw_bytes, int32 offset, int32 count)`** — Decodes a sub-slice of `raw_bytes`. Returns `""` if `raw_bytes == null` or `count <= 0`. **Throws** `IndexOutOfBoundsException` if `offset < 0`, `offset > raw_bytes.length`, or `count > raw_bytes.length - offset`.

## Interface Implementations

- **`int32 hash_code()`** — Computes a 32-bit polynomial rolling hash (`h = h * 31 + char_code`). May return negative numbers or `0`.
- **`bool equals(String other)`** — Returns `false` if `other == null`, otherwise `this.data == other.data`.
- **`int32 compare_to(String other)`** — Lexicographical code-unit comparison. Returns `1` if `other == null`, negative if `this < other`, `0` if equal, positive if `this > other`.
- **`String clone()`** — Returns `new String(this.data)`.
- **`String to_string()`** — Returns `this`.

## Operator Overloads

| Operator | Behavior |
| :--- | :--- |
| `operator+(String other)` | Concatenates `this.data + other.data`. Returns `this` if `other == null`. |
| `operator+(string other)` | Concatenates `this.data + other`. Returns `this` if `other == null`. |
| `operator==(String other)` | Content equality; returns `false` if `other == null`. |
| `operator!=(String other)` | Content inequality; returns `true` if `other == null`. |
| `operator<(String other)` | `this.compare_to(other) < 0`. |
| `operator<=(String other)` | `this.compare_to(other) <= 0`. |
| `operator>(String other)` | `this.compare_to(other) > 0`. |
| `operator>=(String other)` | `this.compare_to(other) >= 0`. |

## Example

```solix
import solix.core.String;

public class StringDemo {
    public static void main() {
        String raw = new String("  alpha,beta,gamma  ");
        String[] parts = raw.trim().split(',');
        String joined = String::join(new String(" | "), parts); // "alpha | beta | gamma"

        String formatted = String::format("count={} hex={:#06x} pi={:.2f}", parts.length, 42, 3.14159);
        // "count=3 hex=0x002a pi=3.14"

        int32 n = String::parse_int(new String("  128 "));      // 128
        int8[] utf8 = formatted.to_utf8_bytes();
        String roundtrip = String::from_utf8_bytes(utf8);
    }
}
```
