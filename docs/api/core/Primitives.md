# `Primitives`

> [!NOTE]
> Package: `solix.core` · Source: `src/core/Primitives.slx` · Native bridge: `natives/solixlib_native/src/string_prim.rs`

## Overview

`Primitives.slx` serves two roles in `solix.core`:

1. It declares **shorthand type aliases** (`int`, `long`, `short`, `byte`, `ubyte`, `ushort`, `uint`, `ulong`, `float`, `double`) mapping conventional names to Solix's fixed-width numeric types.
2. It provides the static utility class **`Primitives`**, offering numeric boundary constants, hardware-friendly 32-bit and 64-bit bitwise operations, IEEE-754 floating-point classification and raw bit reinterpretation, generic hashing fallback (`hash_any<T>`), and lightweight ASCII character helpers.

All methods are stateless static functions with zero heap allocation. Use `Primitives` for low-level bit manipulation, hash table internals, and numeric edge-case checks; use [`solix.math.Math`](../math/Math.md) for arithmetic, trigonometric, logarithmic, and rounding operations.

## Type Aliases

| Alias | Target Type | Signed | Width |
| :--- | :--- | :--- | :--- |
| `byte` | `int8` | Yes | 8-bit |
| `ubyte` | `uint8` | No | 8-bit |
| `short` | `int16` | Yes | 16-bit |
| `ushort` | `uint16` | No | 16-bit |
| `int` | `int32` | Yes | 32-bit |
| `uint` | `uint32` | No | 32-bit |
| `long` | `int64` | Yes | 64-bit |
| `ulong` | `uint64` | No | 64-bit |
| `float` | `float32` | Yes | 32-bit IEEE-754 |
| `double` | `float64` | Yes | 64-bit IEEE-754 |

## Declaration

```solix
public class Primitives
```

## Public Static Fields (Constants)

| Field | Type | Value | Description |
| :--- | :--- | :--- | :--- |
| `MIN_INT8` | `int8` | `-128` | Minimum signed 8-bit integer. |
| `MAX_INT8` | `int8` | `127` | Maximum signed 8-bit integer. |
| `MIN_UINT8` | `uint8` | `0` | Minimum unsigned 8-bit integer. |
| `MAX_UINT8` | `uint8` | `255` | Maximum unsigned 8-bit integer. |
| `MIN_INT16` | `int16` | `-32768` | Minimum signed 16-bit integer. |
| `MAX_INT16` | `int16` | `32767` | Maximum signed 16-bit integer. |
| `MIN_UINT16` | `uint16` | `0` | Minimum unsigned 16-bit integer. |
| `MAX_UINT16` | `uint16` | `65535` | Maximum unsigned 16-bit integer. |
| `MIN_INT32` | `int32` | `-2147483648` | Minimum signed 32-bit integer (`-2147483647 - 1`). |
| `MAX_INT32` | `int32` | `2147483647` | Maximum signed 32-bit integer. |
| `MIN_INT` | `int32` | `-2147483648` | Alias for `MIN_INT32`. |
| `MAX_INT` | `int32` | `2147483647` | Alias for `MAX_INT32`. |
| `MIN_INT64` | `int64` | `-9223372036854775808L` | Minimum signed 64-bit integer (`-9223372036854775807L - 1L`). |
| `MAX_INT64` | `int64` | `9223372036854775807L` | Maximum signed 64-bit integer. |
| `NaN` | `float64` | `Primitives::nan()` | IEEE-754 quiet NaN. |
| `POSITIVE_INFINITY` | `float64` | `Primitives::pos_inf()` | IEEE-754 positive infinity (`+∞`). |
| `NEGATIVE_INFINITY` | `float64` | `Primitives::neg_inf()` | IEEE-754 negative infinity (`-∞`). |
| `MIN_DOUBLE` | `float64` | `Primitives::min_double()` | Smallest **positive normal** `float64` (`f64::MIN_POSITIVE`, ≈ `2.225e-308`), **not** `-MAX_DOUBLE`. |
| `MAX_DOUBLE` | `float64` | `Primitives::max_double()` | Largest finite `float64` (`f64::MAX`, ≈ `1.797e+308`). |

> [!WARNING]
> `Primitives::MIN_DOUBLE` equals IEEE-754 `f64::MIN_POSITIVE` (the smallest positive normal value), **not** the most negative finite double. Use `-Primitives::MAX_DOUBLE` when initializing a maximum-tracking variable!

> [!NOTE]
> All static constant fields are declared mutable (`public static`, not `final`). Avoid reassigning them. Also note that `MIN_UINT32`, `MAX_UINT32`, `MIN_UINT64`, and `MAX_UINT64` are not defined on `Primitives`.

## 32-Bit Bitwise Methods

| Method | Description & Edge Cases |
| :--- | :--- |
| `int32 count_leading_zeros32(int32 value)` | Counts leading zero bits in the 32-bit two's-complement representation (unsigned interpretation). Returns `32` when `value == 0`. |
| `int32 count_trailing_zeros32(int32 value)` | Counts trailing zero bits from the least-significant bit. Returns `32` when `value == 0`. |
| `int32 bit_count32(int32 value)` | Returns the population count (number of set `1` bits) across all 32 bits. |
| `int32 reverse_bytes32(int32 value)` | Reverses the 4 bytes of `value` (endianness swap). |
| `int32 rotate_left32(int32 value, int32 distance)` | Rotates all 32 bits left by `distance` (wraps modulo 32 via unsigned `rotate_left`). |
| `int32 rotate_right32(int32 value, int32 distance)` | Rotates all 32 bits right by `distance` (wraps modulo 32 via unsigned `rotate_right`). |
| `int32 highest_one_bit32(int32 value)` | Isolates the highest set `1` bit. Returns `0` for `0`, and `MIN_INT32` (`0x80000000`) for any negative input. |
| `int32 lowest_one_bit32(int32 value)` | Isolates the lowest set `1` bit via `value & (-value)`. Returns `0` for `0`, and `MIN_INT32` for `MIN_INT32`. |
| `bool is_power_of_two32(int32 value)` | Returns `true` strictly for positive powers of two (`1, 2, 4, ..., 1073741824`). Returns `false` for `0` and all negative values. |
| `int32 next_power_of_two32(int32 value)` | Returns the smallest power of two `>= value`. Returns `1` for any `value <= 1`, and **clamps** to `1073741824` (`2^30`) for any `value >= 1073741824` instead of overflowing. |

## 64-Bit Bitwise Methods

| Method | Description & Edge Cases |
| :--- | :--- |
| `int32 count_leading_zeros64(int64 value)` | Counts leading zero bits across all 64 bits (unsigned interpretation). Returns `64` when `value == 0L`. |
| `int32 count_trailing_zeros64(int64 value)` | Counts trailing zero bits across all 64 bits. Returns `64` when `value == 0L`. |
| `int32 bit_count64(int64 value)` | Returns the population count (number of set `1` bits) across all 64 bits. |
| `int64 reverse_bytes64(int64 value)` | Reverses the 8 bytes of `value` (64-bit endianness swap). |
| `int64 rotate_left64(int64 value, int32 distance)` | Rotates all 64 bits left by `distance` (wraps modulo 64). |
| `int64 rotate_right64(int64 value, int32 distance)` | Rotates all 64 bits right by `distance` (wraps modulo 64). |
| `bool is_power_of_two64(int64 value)` | Returns `true` strictly for positive 64-bit powers of two. Returns `false` for `0L` and negative values. |

## Floating-Point Checks & Constants

- **`bool is_nan(float64 value)`** — Returns `true` if `value` is IEEE-754 `NaN` (remember `x == x` is `false` for `NaN`, so always use this method).
- **`bool is_infinite(float64 value)`** — Returns `true` if `value` is `+∞` or `-∞`.
- **`bool is_finite(float64 value)`** — Returns `true` if `value` is neither `NaN` nor infinite (i.e., zero, subnormal, or normal finite number).
- **`float64 nan()`** — Returns IEEE-754 quiet `NaN`.
- **`float64 pos_inf()`** — Returns IEEE-754 `+∞`.
- **`float64 neg_inf()`** — Returns IEEE-754 `-∞`.
- **`float64 min_double()`** — Returns `f64::MIN_POSITIVE` (smallest positive normal `float64`).
- **`float64 max_double()`** — Returns `f64::MAX` (largest finite `float64`).

## IEEE-754 Raw Bit Conversions

- **`int32 float_to_raw_bits(float64 value)`** — Narrows `value` to IEEE-754 32-bit `float32` (`value as f32`) and returns its raw 32-bit pattern as an `int32`. Precision beyond 24 mantissa bits is rounded/lost during narrowing.
- **`float64 raw_bits_to_float(int32 bits)`** — Interprets the 32 bits of `bits` as an IEEE-754 `float32` and widens the exact value to `float64`.
- **`int64 double_to_raw_bits(float64 value)`** — Returns the exact 64-bit IEEE-754 bit representation of `value` as an `int64` (preserves sign bit, including `-0.0`).
- **`float64 raw_bits_to_double(int64 bits)`** — Reinterprets `bits` as an exact 64-bit IEEE-754 `float64`.

> [!NOTE]
> `float_to_raw_bits` accepts `float64` (not `float32`) because the native bridge casts `args[0].as_f64() as f32`. Use `double_to_raw_bits` / `raw_bits_to_double` when lossless round-tripping of `float64` values is required.

## Generic Hashing

### `int32 hash_any<T>(T value)`

Computes a 32-bit hash code for any value `T`:

1. If `value == null`, returns `0`.
2. If `value instanceof string` (raw string), computes a 64-bit FNV-1a hash over its UTF-8 bytes, XOR-folds to 31 non-negative bits (`& 0x7FFFFFFF`), and maps `0` to `1`.
3. If `value instanceof solix::core::IHashable` (including boxed [`String`](String.md)), calls and returns `value.hash_code()` verbatim (which **may** be negative or `0`).
4. Otherwise, hashes the raw 64-bit VM payload using a SplitMix64 finalizer, masks to 31 non-negative bits, and maps `0` to `1`.

> [!WARNING]
> Because `hash_any` hashes raw `string` with FNV-1a and boxed `String` via `String::hash_code()` (polynomial rolling hash × 31), a raw `string` and a boxed `String` containing identical text produce **different** hashes. Do not mix `string` and `String` keys in the same hash table.

## ASCII Character Utilities

All character helpers operate strictly on the 7-bit ASCII range (`0x00`–`0x7F`):

| Method | Behavior |
| :--- | :--- |
| `bool is_digit(char character)` | `true` for `'0'` through `'9'`. |
| `bool is_letter(char character)` | `true` for `'a'`–`'z'` or `'A'`–`'Z'`. |
| `bool is_whitespace(char character)` | `true` for `' '`, `'\t'`, `'\n'`, and `'\r'` only (does **not** match `'\v'`, `'\f'`, or Unicode whitespace). |
| `bool is_upper_case(char character)` | `true` for `'A'` through `'Z'`. |
| `bool is_lower_case(char character)` | `true` for `'a'` through `'z'`. |
| `char to_upper_case(char character)` | Converts `'a'`–`'z'` to `'A'`–`'Z'`; returns all other characters unchanged. |
| `char to_lower_case(char character)` | Converts `'A'`–`'Z'` to `'a'`–`'z'`; returns all other characters unchanged. |

## Example

```solix
import solix.core.Primitives;

public class PrimitivesDemo {
    public static void main() {
        int32 cap = Primitives::next_power_of_two32(19);     // 32
        int32 ones = Primitives::bit_count32(0b101101);      // 4
        int32 swapped = Primitives::reverse_bytes32(0x12345678);

        float64 bad = 0.0 / 0.0;
        bool is_bad = Primitives::is_nan(bad);               // true
        bool is_ok = Primitives::is_finite(3.14);            // true

        int64 neg_zero_bits = Primitives::double_to_raw_bits(-0.0); // sign bit is 1 (< 0L)
        char upper = Primitives::to_upper_case('g');                // 'G'
    }
}
```
