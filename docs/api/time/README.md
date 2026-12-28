# `solix.time`

Elapsed durations, monotonic timestamps, wall-clock calendar timestamps, and a pausable stopwatch for benchmarking and scheduling.

## Modules

| Module | Primary Declarations | Summary |
| :--- | :--- | :--- |
| [`DateTime`](DateTime.md) | `DateTime` | Wall-clock calendar timestamp with millisecond resolution (`epoch_millis`), UTC or local timezone components, arithmetic, and ISO-8601 formatting. |
| [`Duration`](Duration.md) | `Duration` | Signed nanosecond time span supporting factory constructors, truncating unit conversions, arithmetic operators, comparison, and `s.nnnnnnnnns` formatting. |
| [`Instant`](Instant.md) | `Instant` | Monotonic steady-clock timestamp for measuring elapsed intervals immune to NTP/system clock adjustments. |
| [`Stopwatch`](Stopwatch.md) | `Stopwatch` | Mutable start/stop/reset/restart timer backed by the monotonic clock, plus static `Stopwatch::sleep(milliseconds)`. |

## Choosing the Right Type

- **Measuring elapsed time or timeouts:** Use **[`Instant`](Instant.md)** for simple point-to-point diffs (`let t0 = Instant::now(); ... t0.elapsed()`) or **[`Stopwatch`](Stopwatch.md)** when you need pause/resume accumulation across multiple segments.
- **Displaying dates, logs, or timestamps:** Use **[`DateTime`](DateTime.md)** (`DateTime::now_utc()` is recommended for logs and persistence). Never measure latency by subtracting two `DateTime` values—wall clocks can jump backward or forward on DST/NTP updates.
- **Representing time spans/intervals:** Use **[`Duration`](Duration.md)** across all APIs; note its signed `int64` nanosecond range covers roughly ±292 years.
