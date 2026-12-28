# `Instant`

> [!NOTE]
> Package: `solix.time` · Source: `src/time/Instant.slx` · Native clock: `natives/solixlib_native/src/math_time.rs`

## Overview

`Instant` represents a point on the process's **monotonic steady clock** (`std::time::Instant`), measured in nanoseconds elapsed since the runtime's first steady-clock access (`STEADY_START_INSTANT`). Because a monotonic clock never jumps backward or forward due to NTP adjustments, manual clock changes, or daylight saving time transitions, `Instant` is the right tool for measuring elapsed durations, enforcing timeouts, and comparing event ordering within a single process run.

### When to Use `Instant` vs Alternatives

- Use **`Instant`** for lightweight, immutable-style point-in-time markers and simple elapsed-time checks (`start.elapsed()`).
- Use **[`Stopwatch`](Stopwatch.md)** when you need a mutable timer with `start()`, `stop()`, `reset()`, and `restart()` semantics.
- Use **[`DateTime`](DateTime.md)** for wall-clock calendar timestamps (logs, database records, ISO-8601 output, comparing times across process restarts or machines).

> [!WARNING]
> **Do not persist or transmit `Instant::to_nanoseconds()` values.** The epoch of `Instant` is an arbitrary process-local monotonic start time (`STEADY_START_INSTANT`), so numbers from different process runs or different machines are not comparable.

> [!NOTE]
> - `duration_since(null)` returns `new Duration(this.nanoseconds)` (effectively measuring since the monotonic origin).
> - `instant + null` and `instant - null` silently return `this`.
> - `equals(null)` returns `false`, and `compare_to(null)` returns `1`.
> - `public int64 nanoseconds` is writable—avoid mutating it directly.
> - Subtraction and addition do not check for 64-bit signed integer overflow.

## Declaration

```solix
public class Instant implements IStringable, IEquatable<Instant>, IComparable<Instant>, ICloneable<Instant>
```

- **Implements:** [`IStringable`](../core/Interfaces.md#istringable), [`IEquatable<Instant>`](../core/Interfaces.md#iequatablet), [`IComparable<Instant>`](../core/Interfaces.md#icomparablet), [`ICloneable<Instant>`](../core/Interfaces.md#icloneablet)

## Public Fields

| Field | Type | Description |
| :--- | :--- | :--- |
| `nanoseconds` | `int64` | Nanoseconds since the process-local monotonic clock origin. |

## Constructors

### `Instant()`

Captures the current monotonic clock reading (equivalent to `Instant::now()`).

### `Instant(int64 nanos)`

Constructs an `Instant` from an explicit nanosecond value relative to the process's steady clock origin.

## Static Factory

### `static Instant now()`

Returns a new `Instant` capturing the current monotonic clock timestamp.

## Elapsed Time & Inspection

- **`Duration elapsed()`** — Reads the current monotonic clock and returns `new Duration(now - this.nanoseconds)`. If `this` lies in the future relative to `now`, the returned `Duration` is negative.
- **`int64 elapsed_millis()`** — Convenience shorthand for `this.elapsed().to_milliseconds()` (truncated toward zero).
- **`Duration duration_since(Instant earlier_instant)`** — Returns `new Duration(this.nanoseconds - earlier_instant.nanoseconds)`. Returns a negative `Duration` if `earlier_instant` is later than `this`. If `earlier_instant == null`, returns `new Duration(this.nanoseconds)`.
- **`int64 to_nanoseconds()`** — Returns the raw `nanoseconds` field.

## Operator Overloads

| Operator | Return Type | Behavior |
| :--- | :--- | :--- |
| `operator-(Instant earlier_instant)` | `Duration` | Delegates to `duration_since(earlier_instant)`. |
| `operator+(Duration added_duration)` | `Instant` | Returns a new `Instant` shifted forward by `added_duration` (returns `this` if `null`). |
| `operator-(Duration subtracted_duration)` | `Instant` | Returns a new `Instant` shifted backward by `subtracted_duration` (returns `this` if `null`). |
| `operator==(Instant other_instant)` | `bool` | Delegates to `equals(other_instant)` (`false` if `null`). |
| `operator!=(Instant other_instant)` | `bool` | Exact inverse of `equals`. |
| `operator<`, `operator<=`, `operator>`, `operator>=` | `bool` | Delegate to `compare_to(other_instant)`. |

## Interface Methods

- **`bool equals(Instant other_instant)`** — Returns `false` if `other_instant == null`, else compares `nanoseconds`.
- **`int32 compare_to(Instant other_instant)`** — Returns `1` if `other_instant == null`, `-1` if earlier, `0` if equal, `1` if later.
- **`Instant clone()`** — Returns `new Instant(this.nanoseconds)`.
- **`String to_string()`** — Formats as `"Instant(<nanoseconds> ns)"`.

## Example

```solix
import solix.time.Duration;
import solix.time.Instant;
import solix.time.Stopwatch;

public class InstantDemo {
    public static void main() {
        Instant start = Instant::now();
        Stopwatch::sleep(25L);
        Instant end = Instant::now();

        Duration took = end - start;
        Duration deadline_offset = Duration::from_seconds(5);
        Instant deadline = start + deadline_offset;

        bool still_before_deadline = end < deadline; // true
        int64 ms = took.to_milliseconds();           // >= 25L
    }
}
```
