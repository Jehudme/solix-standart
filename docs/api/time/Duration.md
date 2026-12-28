# `Duration`

> [!NOTE]
> Package: `solix.time` · Source: `src/time/Duration.slx`

## Overview

`Duration` represents a signed length of time stored internally as a 64-bit integer count of nanoseconds (`nanoseconds`). Negative durations are fully supported, allowing `Duration` to represent both forward intervals and backward differences (such as `earlier_instant - later_instant`).

All arithmetic, comparison, and factory operations return new `Duration` instances without modifying `this`, giving `Duration` immutable-style semantics—though note that its backing field `nanoseconds` is `public` and writable.

### Range & Precision

- **Maximum range:** `±9,223,372,036,854,775,807` nanoseconds ≈ **±292.47 years** (signed `int64`).
- **When to use it:** Use `Duration` for timeouts, elapsed intervals, date/instant offsets, and unit conversions. Do **not** use `Duration` to store multi-century calendar spans exceeding ±292 years.

> [!WARNING]
> **Overflow & null handling in `src/time/Duration.slx`:**
> - **Silent wrapping/overflow:** `from_millis`, `from_seconds`, `from_minutes`, `from_hours`, `from_days`, `add`, `subtract`, and `multiply` do **not** check for 64-bit signed integer overflow. Only `divide` checks for division by zero and `MIN_INT64 / -1`.
> - **Truncation on conversion:** `to_milliseconds()`, `to_seconds()`, `to_minutes()`, `to_hours()`, and `to_days()` use integer division, truncating toward zero (e.g., `Duration::from_millis(1999).to_seconds()` returns `1L`, and `Duration::from_millis(-1999).to_seconds()` returns `-1L`).
> - **`null` operands:** `add(null)` and `subtract(null)` silently return `this` unchanged; `equals(null)` returns `false`; `compare_to(null)` returns `1`.
> - **Mutable public field:** `public int64 nanoseconds` can be mutated externally—prefer constructing new `Duration` objects instead.

## Declaration

```solix
public class Duration implements IStringable, IEquatable<Duration>, IComparable<Duration>, ICloneable<Duration>
```

- **Implements:** [`IStringable`](../core/Interfaces.md#istringable), [`IEquatable<Duration>`](../core/Interfaces.md#iequatablet), [`IComparable<Duration>`](../core/Interfaces.md#icomparablet), [`ICloneable<Duration>`](../core/Interfaces.md#icloneablet)

## Public Fields

| Field | Type | Description |
| :--- | :--- | :--- |
| `nanoseconds` | `int64` | Signed duration magnitude in nanoseconds. |

## Constructors

### `Duration()`

Creates a zero-length duration (`nanoseconds = 0L`).

### `Duration(int64 nanos)`

Creates a duration initialized to `nanos` nanoseconds (positive, zero, or negative).

## Static Factory Methods

| Method | Conversion Factor | Max Safe Magnitude |
| :--- | :--- | :--- |
| `static Duration from_nanos(int64 nanos)` | `1` ns | ±9.22 × 10¹⁸ ns |
| `static Duration from_millis(int64 millis)` | `× 1,000,000L` | ±9.22 × 10¹² ms |
| `static Duration from_seconds(int64 seconds)` | `× 1,000,000,000L` | ±9.22 × 10⁹ s |
| `static Duration from_minutes(int64 minutes)` | `× 60L` seconds | ±1.53 × 10⁸ min |
| `static Duration from_hours(int64 hours)` | `× 60L` minutes | ±2.56 × 10⁶ h |
| `static Duration from_days(int64 days)` | `× 24L` hours | ±106,751 days |
| `static Duration zero()` | `0L` ns | — |

## Unit Conversion Methods

All conversions return `int64` truncated toward zero:

- **`int64 to_nanoseconds()`** — Returns the raw `nanoseconds` field.
- **`int64 to_milliseconds()`** — Returns `nanoseconds / 1,000,000L`.
- **`int64 to_seconds()`** — Returns `nanoseconds / 1,000,000,000L`.
- **`int64 to_minutes()`** — Returns `to_seconds() / 60L`.
- **`int64 to_hours()`** — Returns `to_minutes() / 60L`.
- **`int64 to_days()`** — Returns `to_hours() / 24L`.

## Arithmetic Methods & Operators

| Method | Operator | Behavior & Exceptions |
| :--- | :--- | :--- |
| `Duration add(Duration other_duration)` | `operator+` | Returns `new Duration(this.nanoseconds + other_duration.nanoseconds)`. Returns `this` if `other_duration == null`. |
| `Duration subtract(Duration other_duration)` | `operator-` | Returns `new Duration(this.nanoseconds - other_duration.nanoseconds)`. Returns `this` if `other_duration == null`. |
| `Duration multiply(int64 scale_factor)` | `operator*` | Returns `new Duration(this.nanoseconds * scale_factor)`. |
| `Duration divide(int64 divisor_factor)` | `operator/` | Returns `new Duration(this.nanoseconds / divisor_factor)` (truncates toward zero). **Throws** `ArithmeticException` if `divisor_factor == 0L`, or if `divisor_factor == -1L && this.nanoseconds == MIN_INT64`. |

## Comparison, Equality, Cloning & Formatting

- **`bool equals(Duration other_duration)`** / **`operator==`** — Returns `false` if `other_duration == null`, else compares `nanoseconds`.
- **`operator!=(Duration other_duration)`** — Exact inverse of `equals`.
- **`int32 compare_to(Duration other_duration)`** — Returns `1` if `other_duration == null`, `-1` if shorter, `0` if equal, `1` if longer.
- **`operator<`**, **`operator<=`**, **`operator>`**, **`operator>=`** — Delegate to `compare_to`.
- **`Duration clone()`** — Returns `new Duration(this.nanoseconds)`.
- **`String to_string()`** — Formats as fixed 9-digit fractional seconds followed by `'s'` (e.g., `"1.500000000s"`, `"-0.000500000s"`, `"0.000000000s"`). Handles sub-second negative durations properly by emitting a leading `'-'`.

## Example

```solix
import solix.core.String;
import solix.time.Duration;

public class DurationDemo {
    public static void main() {
        Duration timeout = Duration::from_seconds(2) + Duration::from_millis(500);
        Duration half = timeout / 2L;

        int64 ms = half.to_milliseconds();   // 1250L
        String text = timeout.to_string();   // "2.500000000s"
        bool longer = timeout > half;        // true
    }
}
```
