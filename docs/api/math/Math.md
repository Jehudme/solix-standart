# `Math`

> [!NOTE]
> Package: `solix.math` · Source: `src/math/Math.slx` · Native bridge: `natives/solixlib_native/src/math_time.rs`

## Overview

`Math` is a stateless static utility class containing fundamental mathematical constants, basic arithmetic/bounds helpers (overloaded for `int32`, `int64`, and `float64`), variadic `min_all`/`max_all`, transcendental functions backed by the host `f64` math library (Rust `std`), rounding operations, and 64-bit integer number-theory helpers.

All methods are static, allocate no heap memory, and are safe to call concurrently from any thread.

### When to Use `Math` vs Alternatives

- Use **`Math`** for scalar arithmetic, trigonometry, logs, powers, rounding, `gcd`/`lcm`/`factorial`/`is_prime`.
- Use **[`solix.core.Primitives`](../core/Primitives.md)** for bit-counting, byte-swapping, power-of-two checks, IEEE-754 classification (`is_nan`, `is_infinite`, `is_finite`), and raw bit conversion.

## Declaration

```solix
public class Math
```

## Public Static Fields (Constants)

| Field | Type | Value | Description |
| :--- | :--- | :--- | :--- |
| `PI` | `float64` | `3.141592653589793` | Ratio of a circle's circumference to its diameter ($\pi$). |
| `EULER` | `float64` | `2.718281828459045` | Euler's number ($e$). |
| `E_CONST` | `float64` | `2.718281828459045` | Alias for `EULER`. |
| `TAU` | `float64` | `6.283185307179586` | Full circle constant ($2\pi$). |
| `EPSILON` | `float64` | `1e-15` (`0.000000000000001`) | General-purpose small tolerance for floating-point comparisons (larger than IEEE-754 machine epsilon `~2.22e-16`). |

> [!NOTE]
> These fields are declared `public static` without `final`; treat them as read-only constants and never reassign them.

## Basic Arithmetic & Bounds

Overloaded for `int32`, `int64`, and `float64`:

| Method | Overloads | Behavior & Edge Cases |
| :--- | :--- | :--- |
| `abs(target_val)` | `int32`, `int64`, `float64` | Returns the non-negative magnitude. For `float64`, converts `-0.0` to `+0.0`. For signed `MIN_INT32` / `MIN_INT64`, negation overflows in two's complement. |
| `min(first_val, second_val)` | `int32`, `int64`, `float64` | Returns the smaller value (`first_val < second_val ? first_val : second_val`). For `float64`, if either input is `NaN`, returns `second_val`. |
| `max(first_val, second_val)` | `int32`, `int64`, `float64` | Returns the larger value (`first_val > second_val ? first_val : second_val`). For `float64`, if either input is `NaN`, returns `second_val`. |
| `clamp(target_val, min_val, max_val)` | `int32`, `int64`, `float64` | Restricts `target_val` to `[min_val, max_val]`. **Throws** [`ArgumentOutOfRangeException`](../core/Exceptions.md#argumentoutofrangeexception) if `min_val > max_val`. |
| `sign(target_val)` | `int32`, `int64`, `float64` → always returns `int32` | Returns `-1` if negative, `1` if positive, `0` if zero (or `NaN` for `float64`). |
| `copy_sign(magnitude, sign_source)` | `int32`, `int64`, `float64` | Returns `abs(magnitude)` with the sign of `sign_source`. The `float64` overload inspects `Primitives::double_to_raw_bits(sign_source) < 0L`, so it correctly distinguishes `-0.0` from `+0.0`. |

> [!WARNING]
> `Math::min`, `Math::max`, and `Math::clamp` do **not** propagate `NaN` symmetrically because they use `<` and `>` comparisons. If `first_val` is `NaN`, `min(NaN, 5.0)` returns `5.0`, whereas `min(5.0, NaN)` returns `NaN`. Check with `Primitives::is_nan()` when `NaN` values are possible.

### Variadic Minimum & Maximum

- **`static int32 min_all<args...>(int32 first_val, args...)`** — Returns the smallest `int32` across `first_val` and all additional variadic arguments (each cast to `int32`).
- **`static int32 max_all<args...>(int32 first_val, args...)`** — Returns the largest `int32` across `first_val` and all additional variadic arguments (each cast to `int32`).

## Exponential & Logarithmic Functions

All delegate directly to the corresponding IEEE-754 `f64` native routines (returning `NaN` or `±∞` per IEEE-754 rules for domain/overflow cases rather than throwing):

- **`static float64 sqrt(float64 input_val)`** — Square root ($\sqrt{x}$). Returns `NaN` for negative inputs.
- **`static float64 cbrt(float64 input_val)`** — Cube root ($\sqrt[3]{x}$). Supports negative inputs.
- **`static float64 hypot(float64 first_coord, float64 second_coord)`** — Computes $\sqrt{x^2 + y^2}$ without undue intermediate overflow or underflow.
- **`static float64 pow(float64 base_val, float64 exponent_val)`** — Raises `base_val` to `exponent_val` ($x^y$).
- **`static float64 exp(float64 input_val)`** — Natural exponential ($e^x$).
- **`static float64 log(float64 input_val)`** — Natural logarithm ($\ln x$, base $e$). Returns `-∞` for `0.0` and `NaN` for negative inputs.
- **`static float64 log10(float64 input_val)`** — Base-10 logarithm ($\log_{10} x$).
- **`static float64 log2(float64 input_val)`** — Base-2 logarithm ($\log_2 x$).

## Trigonometric Functions & Angle Conversion

All trigonometric functions operate in **radians**.

- **`static float64 sin(float64 angle_radians)`** — Sine.
- **`static float64 cos(float64 angle_radians)`** — Cosine.
- **`static float64 tan(float64 angle_radians)`** — Tangent.
- **`static float64 asin(float64 input_val)`** — Arcsine; returns radians in $[-\pi/2, \pi/2]$ (or `NaN` if $|x| > 1$).
- **`static float64 acos(float64 input_val)`** — Arccosine; returns radians in $[0, \pi]$ (or `NaN` if $|x| > 1$).
- **`static float64 atan(float64 input_val)`** — Arctangent; returns radians in $[-\pi/2, \pi/2]$.
- **`static float64 atan2(float64 y_coord, float64 x_coord)`** — Quadrant-aware arctangent of `y_coord / x_coord` in $[-\pi, \pi]$. Note argument order: `y` **first**, `x` **second**.
- **`static float64 to_radians(float64 degrees_angle)`** — Converts degrees to radians (`degrees_angle * (PI / 180.0)`).
- **`static float64 to_degrees(float64 radians_angle)`** — Converts radians to degrees (`radians_angle * (180.0 / PI)`).

## Hyperbolic Functions

- **`static float64 sinh(float64 input_val)`** — Hyperbolic sine.
- **`static float64 cosh(float64 input_val)`** — Hyperbolic cosine.
- **`static float64 tanh(float64 input_val)`** — Hyperbolic tangent (bounded in $[-1, 1]$).

## Rounding & Truncation

- **`static float64 floor(float64 input_val)`** — Largest integer value $\le x$ (rounds toward $-\infty$).
- **`static float64 ceil(float64 input_val)`** — Smallest integer value $\ge x$ (rounds toward $+\infty$).
- **`static float64 round(float64 input_val)`** — Nearest integer, rounding **halfway cases away from zero** (Rust `f64::round` semantics: `2.5 → 3.0`, `-2.5 → -3.0`).
- **`static float64 trunc(float64 input_val)`** — Discards the fractional part (rounds toward zero).

## Integer Number-Theory Utilities

### `static int64 gcd(int64 first_val, int64 second_val)`

Computes the non-negative greatest common divisor using Euclidean division on negated operands (so `MIN_INT64` can be handled internally without immediate overflow). Returns `0L` when both inputs are `0L`.

- **Throws:** `ArithmeticException` if the result itself equals `2^63` (i.e., `gcd(MIN_INT64, 0)` or `gcd(MIN_INT64, MIN_INT64)`).

### `static int64 lcm(int64 first_val, int64 second_val)`

Computes the non-negative least common multiple. Returns `0L` if either operand is `0L`.

- **Throws:** `ArithmeticException` if either operand is `MIN_INT64` (when the other is non-zero) or if the product overflows signed `int64`.

### `static int64 factorial(int32 target_number)`

Computes `target_number!` iteratively as a signed `int64` (`0! == 1`, `1! == 1`, up to `20! == 2,432,902,008,176,640,000`).

- **Throws:** [`ArgumentOutOfRangeException`](../core/Exceptions.md#argumentoutofrangeexception) if `target_number < 0` or `target_number > 20` (since `21!` exceeds `int64` capacity).

### `static bool is_prime(int64 candidate)`

Tests primality via deterministic $6k \pm 1$ trial division up to $\sqrt{\text{candidate}}$ (using overflow-safe `test_factor <= candidate / test_factor`). Returns `false` for all values `<= 1L`.

- **Complexity:** $O(\sqrt{n})$ worst case—fast for small/medium values, but slow for large 64-bit primes near `MAX_INT64`.

## Example

```solix
import solix.math.Math;

public class MathDemo {
    public static void main() {
        int32 clamped = Math::clamp(150, 0, 100);           // 100
        int32 smallest = Math::min_all(9, 3, 7, 1, 5);      // 1
        float64 distance = Math::hypot(3.0, 4.0);           // 5.0
        float64 angle = Math::atan2(1.0, 1.0);              // PI / 4
        float64 degrees = Math::to_degrees(angle);          // 45.0

        int64 g = Math::gcd(48L, 18L);                      // 6L
        int64 l = Math::lcm(12L, 18L);                      // 36L
        int64 f = Math::factorial(10);                      // 3628800L
        bool p = Math::is_prime(97L);                       // true
    }
}
```
