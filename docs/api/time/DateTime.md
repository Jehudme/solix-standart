# `DateTime`

> [!NOTE]
> Package: `solix.time` · Source: `src/time/DateTime.slx` · Native clock/TZ: `natives/solixlib_native/src/math_time.rs`

## Overview

`DateTime` represents a wall-clock calendar timestamp stored as **milliseconds since the Unix epoch** (`1970-01-01T00:00:00.000Z`) alongside a timezone mode flag (`is_utc_flag`) and precomputed calendar components (`year`, `month`, `day`, `hour`, `minute`, `second`, `millisecond`). Calendar decomposition uses Howard Hinnant's civil-from-days algorithm inside the native bridge.

### When to Use `DateTime` vs Alternatives

- Use **`DateTime`** for human-readable dates, log timestamps, HTTP headers, filenames, and persisted epoch timestamps. Prefer **`DateTime::now_utc()`** for logs, storage, and cross-machine comparisons.
- Use **[`Instant`](Instant.md)** or **[`Stopwatch`](Stopwatch.md)** to measure elapsed durations or enforce timeouts—system wall clocks can jump backward/forward due to NTP or manual changes.

> [!WARNING]
> **Timezone, equality & precision pitfalls in `src/time/DateTime.slx`:**
> - **Local timezone resolution on Unix reads `/etc/localtime` directly** (TZif v1/v2/v3). It ignores the `TZ` environment variable, and if `/etc/localtime` is missing/unreadable (or on non-Unix platforms), local offset silently falls back to **`0` (UTC)**!
> - **ISO-8601 suffix mismatch:** `to_iso_string()` appends `'Z'` for UTC instances (`2026-12-28T00:05:00.123Z`), but **omits** any offset or `'Z'` for local instances (`2026-12-27T19:05:00.123`).
> - **`equals()` and `compare_to()` ignore `is_utc()`:** Two `DateTime` instances with the same `epoch_millis` are considered equal even if one is UTC and the other is local.
> - **Millisecond truncation on arithmetic:** `add(Duration)` and `subtract(Duration)` call `duration.to_milliseconds()`, silently discarding sub-millisecond nanoseconds.
> - **`subtract(null)` quirk:** `dt.subtract((DateTime)null)` returns `Duration::from_millis(this.epoch_millis_val)` instead of throwing or returning zero.

## Declaration

```solix
public class DateTime implements IStringable, IEquatable<DateTime>, IComparable<DateTime>, ICloneable<DateTime>
```

- **Implements:** [`IStringable`](../core/Interfaces.md#istringable), [`IEquatable<DateTime>`](../core/Interfaces.md#iequatablet), [`IComparable<DateTime>`](../core/Interfaces.md#icomparablet), [`ICloneable<DateTime>`](../core/Interfaces.md#icloneablet)

## Constructor

### `DateTime(int64 epoch_ms, bool is_utc)`

Creates a `DateTime` from Unix epoch milliseconds and resolves its calendar fields in either UTC (`is_utc == true`) or the host's local timezone (`is_utc == false`). Negative `epoch_ms` values correctly represent timestamps before 1970-01-01 using Euclidean division.

## Static Factory Methods

| Method | Behavior |
| :--- | :--- |
| `static DateTime now()` | Returns the current system wall-clock time in **local** mode (`is_utc = false`). |
| `static DateTime now_local()` | Alias for `DateTime::now()`. |
| `static DateTime now_utc()` | Returns the current system wall-clock time in **UTC** mode (`is_utc = true`). |
| `static DateTime utc_now()` | Alias for `DateTime::now_utc()`. |
| `static DateTime from_epoch_millis(int64 epoch_ms, bool is_utc)` | Alias for `new DateTime(epoch_ms, is_utc)`. |

## Component Accessors

All accessors return cached fields computed at construction time (`O(1)`, no native call):

- **`int64 epoch_millis()`** — Signed milliseconds since `1970-01-01T00:00:00.000Z`.
- **`bool is_utc()`** — `true` if formatted/decomposed as UTC, `false` if local time.
- **`int32 year()`** — Full proleptic Gregorian year (e.g., `2026`).
- **`int32 month()`** — Month of year (`1`–`12`).
- **`int32 day()`** — Day of month (`1`–`31`).
- **`int32 hour()`** — Hour of day (`0`–`23`).
- **`int32 minute()`** — Minute of hour (`0`–`59`).
- **`int32 second()`** — Second of minute (`0`–`59`).
- **`int32 millisecond()`** — Millisecond within the second (`0`–`999`).

## Arithmetic Methods & Operators

| Method | Operator | Return Type | Behavior |
| :--- | :--- | :--- | :--- |
| `DateTime add(Duration duration)` | `operator+` | `DateTime` | Returns a new `DateTime` (preserving `is_utc()`) offset forward by `duration.to_milliseconds()`. Returns `this` if `duration == null`. |
| `DateTime subtract(Duration duration)` | `operator-` | `DateTime` | Returns a new `DateTime` (preserving `is_utc()`) offset backward by `duration.to_milliseconds()`. Returns `this` if `duration == null`. |
| `Duration subtract(DateTime earlier_time)` | `operator-` | `Duration` | Returns `Duration::from_millis(this.epoch_millis() - earlier_time.epoch_millis())`. If `earlier_time == null`, returns `Duration::from_millis(this.epoch_millis())`. |

## Comparison, Equality, Cloning & Formatting

- **`bool equals(DateTime other_time)`** / **`operator==`** — Returns `false` if `other_time == null`, else compares `epoch_millis()` only (ignores `is_utc()`).
- **`operator!=(DateTime other_time)`** — Exact inverse of `equals`.
- **`int32 compare_to(DateTime other_time)`** — Compares `epoch_millis()`. Returns `1` if `other_time == null`, `-1` if earlier, `0` if equal, `1` if later.
- **`operator<`**, **`operator<=`**, **`operator>`**, **`operator>=`** — Delegate to `compare_to`.
- **`DateTime clone()`** — Returns `new DateTime(this.epoch_millis_val, this.is_utc_flag)`.
- **`String to_iso_string()`** — Formats as:
  - UTC: `YYYY-MM-DDTHH:MM:SS.mmmZ` (via native `native_iso8601`).
  - Local: `YYYY-MM-DDTHH:MM:SS.mmm` (no timezone offset suffix).
- **`String to_string()`** — Alias for `to_iso_string()`.

## Example

```solix
import solix.core.String;
import solix.time.DateTime;
import solix.time.Duration;

public class DateTimeDemo {
    public static void main() {
        DateTime now_utc = DateTime::now_utc();
        DateTime tomorrow = now_utc + Duration::from_days(1);

        Duration diff = tomorrow - now_utc;          // 24h
        String iso = now_utc.to_iso_string();        // "2026-12-28T00:05:00.123Z"
        int32 year = now_utc.year();
        int32 month = now_utc.month();
        int32 day = now_utc.day();
    }
}
```
