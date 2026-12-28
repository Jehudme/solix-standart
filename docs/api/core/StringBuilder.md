# `StringBuilder`

> [!NOTE]
> Package: `solix.core` · Source: `src/core/StringBuilder.slx`

## Overview

`StringBuilder` is a mutable, dynamically resized character buffer (`char[]`) designed for incremental string assembly, formatting, and in-place editing. Most mutating methods return `this` to support fluent method chaining.

### Performance & When to Use It

- Because [`String`](String.md) is immutable, concatenating inside a loop with `+` copies the entire prefix on every step (`O(n²)` total work). `StringBuilder` doubles its internal buffer capacity on growth, giving **amortized `O(1)` appends** and `O(n)` total work.
- Internal capacity starts at a minimum of **16** characters and grows up to a hard cap of **`1,073,741,824` (`2^30`)** characters.
- `StringBuilder` is **not thread-safe**. Synchronize external access if multiple threads mutate the same instance.

> [!TIP]
> If you know the approximate final size ahead of time, pass it to `new StringBuilder(initial_capacity)` to eliminate intermediate reallocations and buffer copies.

> [!WARNING]
> **Silent clamping & no-op behaviors in `src/core/StringBuilder.slx`:**
> - **Hard cap (`1,073,741,824` chars):** Appends or inserts that would exceed `1,073,741,824` characters silently do nothing (`return this;`) rather than throwing an exception.
> - **`insert(index, text)` clamps out-of-range indices:** If `index < 0` or `index > length()`, `index` is silently clamped to `length()` (appends to the end) instead of throwing.
> - **`delete_range(start_index, length_to_remove)` clamps/no-ops:** Negative `start_index`, non-positive `length_to_remove`, or `start_index >= length()` silently do nothing; oversized `length_to_remove` is clamped to the remaining characters.
> - **`append(string)` / `insert(index, string)` allocation note:** Raw `string` overloads internally construct a temporary `new String(text)` and call `.to_chars()`. If appending repeatedly in a very tight loop, pre-converting a constant to `char[]` avoids repeated allocations.

## Declaration

```solix
public class StringBuilder implements IStringable
```

- **Implements:** [`IStringable`](Interfaces.md#istringable)

## Constructors

| Constructor | Behavior |
| :--- | :--- |
| `StringBuilder()` | Creates an empty builder with initial capacity `16`. |
| `StringBuilder(int32 initial_capacity)` | Creates an empty builder with capacity `max(initial_capacity, 16)`. |
| `StringBuilder(String initial_text)` | Initializes capacity to `max(len * 2, 16)` and appends `initial_text` if non-null. |
| `StringBuilder(string initial_text)` | Initializes capacity to `max(len * 2, 16)` and appends `initial_text` if non-null. |

## Capacity & State Methods

- **`void ensure_capacity(int32 minimum_capacity)`** — Ensures the backing `char[]` holds at least `minimum_capacity` characters. Ignores values `<= 0` and caps at `1,073,741,824`. When growing, allocates `max(capacity * 2, minimum_capacity)` (capped at `2^30`) and copies existing characters.
- **`int32 length()`** — Returns the current number of characters stored (`count`).
- **`int32 capacity()`** — Returns the allocated length of the internal `char[]` buffer.
- **`void clear()`** — Resets `length()` to `0` without shrinking or zeroing the backing buffer (useful for reusing a builder across loop iterations).

## Appending Methods

Every append method returns `this` for chaining. Passing `null` or empty text safely returns `this` unchanged.

- **`StringBuilder append(String text)`** — Appends the characters of `text` (no-op if `text == null` or `text.data == null`).
- **`StringBuilder append(string text)`** — Appends a raw `string` (no-op if `null` or empty).
- **`StringBuilder append(char[] characters)`** — Appends all elements of `characters` (no-op if `null`, empty, or exceeding the `2^30` cap).
- **`StringBuilder append_char(char character)`** — Appends a single `char` (no-op if already at `2^30` characters).
- **`StringBuilder append_int(int32 value)`** — Appends the base-10 decimal text of `value` via `String::from_int32`.
- **`StringBuilder append_long(int64 value)`** — Appends the base-10 decimal text of `value` via `String::from_int64`.
- **`StringBuilder append_double(float64 value)`** — Appends `value` formatted with 6 decimal places via `String::from_float64`.
- **`StringBuilder append_bool(bool value)`** — Appends `"true"` or `"false"` via `String::from_bool`.
- **`StringBuilder append_line(String text)`** — Appends `text` followed by `'\n'`.
- **`StringBuilder append_line(string text)`** — Appends raw `text` followed by `'\n'`.
- **`StringBuilder append_line()`** — Appends a single `'\n'` line feed.

## Editing Methods

- **`StringBuilder insert(int32 index, String text)`** — Inserts `text` at `index`, shifting subsequent characters right. No-op if `text == null`. If `index < 0 || index > length()`, appends at the end. Returns `this`.
- **`StringBuilder insert(int32 index, string text)`** — Raw `string` overload of `insert`. No-op if `null`, empty, or exceeding the `2^30` cap. Returns `this`.
- **`StringBuilder delete_range(int32 start_index, int32 length_to_remove)`** — Removes up to `length_to_remove` characters starting at `start_index`, shifting remaining characters left. Silently clamps oversized lengths and ignores invalid ranges. Returns `this`.
- **`StringBuilder remove(int32 start_index, int32 length_to_remove)`** — Alias for `delete_range`. Returns `this`.
- **`StringBuilder replace(char old_character, char new_character)`** — Replaces every occurrence of `old_character` in the buffer with `new_character` in place. Returns `this`.
- **`StringBuilder reverse()`** — Reverses all characters in the buffer in place (`O(n)` time, `O(1)` extra space). Returns `this`.
- **`char char_at(int32 index)`** — Returns the character at `index`. **Throws** `IndexOutOfBoundsException` if `index < 0 || index >= length()`.
- **`void set_char_at(int32 index, char character)`** — Overwrites the character at `index`. **Throws** `IndexOutOfBoundsException` if `index < 0 || index >= length()`.

## Conversion Methods

- **`char[] to_chars()`** — Allocates and returns a new `char[]` containing a snapshot copy of the current `length()` characters.
- **`String to_string()`** — Returns an immutable [`String`](String.md) snapshot built from `to_chars()`. Subsequent mutations to the `StringBuilder` do not affect the returned `String`.

## Example

```solix
import solix.core.String;
import solix.core.StringBuilder;

public class StringBuilderDemo {
    public static void main() {
        StringBuilder sb = new StringBuilder(64);
        sb.append("items: ");
        for (int32 i = 0; i < 4; i = i + 1) {
            if (i > 0) {
                sb.append(", ");
            }
            sb.append_int(i);
        }
        sb.append_line();
        sb.insert(0, "[log] ");
        sb.replace(',', ';');

        String output = sb.to_string(); // "[log] items: 0; 1; 2; 3\n"
        sb.clear();                     // reuse buffer with length() == 0
    }
}
```
