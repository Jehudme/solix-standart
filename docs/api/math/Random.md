# `Random`

> [!NOTE]
> Package: `solix.math` · Source: `src/math/Random.slx` · Native seed: `natives/solixlib_native/src/math_time.rs`

## Overview

`Random` is a self-contained, seedable 64-bit pseudorandom number generator (PRNG) implemented purely in Solix using the **SplitMix64** algorithm. Each `Random` instance owns a single 64-bit state word (`prng_state`), so generators are tiny, fast, and independent—two instances initialized with the same seed produce the exact same sequence of outputs.

### Thread Safety & Security

- **Not thread-safe:** Mutating `prng_state` from multiple threads concurrently introduces data races. Use one `Random` instance per thread or guard shared access with a lock.
- **Not cryptographically secure:** SplitMix64 is predictable and has only 64 bits of state, and the default constructor seeds from wall-clock `SystemTime::now()` in nanoseconds. Never use `Random` for passwords, session tokens, nonces, salts, or keys.

> [!WARNING]
> **Bounded integer edge cases & modulo bias:**
> - `next_int32(upper_bound)` and `next_int32(lower_bound, upper_bound)` reduce raw random bits using `%` instead of rejection sampling. When the range does not evenly divide $2^{31}$ (or $2^{63}$ for wide spans), smaller values are slightly more likely (modulo bias). This is negligible for small bounds (e.g., dice rolls or shuffling small lists) but noticeable for very large ranges.
> - Seed `0L` is silently replaced with the constant `0x853c49e6748fea9bL`. Passing `0L` is still deterministic, producing the same sequence as passing `0x853c49e6748fea9bL`.

## Declaration

```solix
public class Random
```

## Constructors

### `Random()`

Creates a generator seeded from `SystemTime::now()` (nanoseconds since the Unix epoch via `native_seed()`). If the returned seed is `0L`, falls back to `0x853c49e6748fea9bL`.

> [!NOTE]
> Constructing two `new Random()` instances back-to-back within the same clock tick may yield the same seed and identical sequences. Pass distinct explicit seeds when creating multiple generators in a tight loop.

### `Random(int64 seed_value)`

Creates a deterministic generator initialized with `seed_value` (or `0x853c49e6748fea9bL` if `seed_value == 0L`).

## Generation Methods

### 64-Bit & 32-Bit Integers

- **`int64 next_int64()`** — Advances the SplitMix64 state by `0x9e3779b97f4a7c15L`, mixes it with the standard SplitMix64 shifts/multipliers (using explicit bit masks so right shifts behave as logical unsigned shifts), and returns a full signed 64-bit pseudorandom integer (positive or negative).
- **`int32 next_int32()`** — Masks the lower 31 bits of `next_int64()` (`& 0x7FFFFFFFL`), returning a **non-negative** `int32` in `[0, 2147483647]` (inclusive).
- **`int32 next_int32(int32 upper_bound)`** — Returns a value in `[0, upper_bound)` (exclusive upper bound).
  - **Throws:** [`IllegalArgumentException`](../core/Exceptions.md#illegalargumentexception) (`parameter_name = "upper_bound"`) if `upper_bound <= 0`.
- **`int32 next_int32(int32 lower_bound, int32 upper_bound)`** — Returns a value in `[lower_bound, upper_bound)` (inclusive lower, exclusive upper). Handles spans larger than `MAX_INT32` (such as `next_int32(-2000000000, 2000000000)`) safely using 64-bit arithmetic.
  - **Throws:** [`IllegalArgumentException`](../core/Exceptions.md#illegalargumentexception) (`parameter_name = "lower_bound"`) if `lower_bound >= upper_bound`.

### Compatibility Aliases

- **`int32 next_int()`** — Alias for `next_int32()`.
- **`int32 next_int(int32 upper_bound)`** — Alias for `next_int32(upper_bound)`.
- **`int32 next_int(int32 lower_bound, int32 upper_bound)`** — Alias for `next_int32(lower_bound, upper_bound)`.

### Floating-Point, Boolean & Byte Buffers

- **`float64 next_float64()`** — Extracts 53 bits of precision from `next_int64()` and divides by $2^{53}$ (`9007199254740992.0`), returning a uniformly spaced `float64` in `[0.0, 1.0)` (inclusive `0.0`, exclusive `1.0`).
- **`float64 next_double()`** — Alias for `next_float64()`.
- **`bool next_bool()`** — Returns `true` or `false` based on the least significant bit of `next_int64()`.
- **`void next_bytes(int8[] target_buffer)`** — Fills every element of `target_buffer` with pseudorandom signed bytes extracted 8 at a time from `next_int64()`. Safely returns immediately if `target_buffer == null` or empty.

## Example

```solix
import solix.math.Random;

public class RandomDemo {
    public static void main() {
        Random rng = new Random(42L); // deterministic seed

        int32 die = rng.next_int32(1, 7);          // 1..6 inclusive
        int32 index = rng.next_int32(100);         // 0..99 inclusive
        float64 unit = rng.next_float64();         // [0.0, 1.0)
        bool flip = rng.next_bool();               // true or false

        int8[] buffer = new int8[16];
        rng.next_bytes(buffer);
    }
}
```
