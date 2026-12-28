# `Stopwatch`

> [!NOTE]
> Package: `solix.time` · Source: `src/time/Stopwatch.slx` · Native clock/sleep: `natives/solixlib_native/src/math_time.rs`

## Overview

`Stopwatch` is a mutable, pausable elapsed-time accumulator backed by the same process-local monotonic steady clock (`std::time::Instant`) as [`Instant`](Instant.md). It supports starting, pausing (`stop()`), resuming (`start()`), clearing (`reset()`), and atomic zero-and-go restarting (`restart()`), making it ideal for benchmarking multi-phase operations and tracking cumulative active time while excluding idle sections.

`Stopwatch` also hosts the utility method `Stopwatch::sleep(int64 milliseconds)` for pausing the current thread.

### Thread Safety & When to Use It

- **Not thread-safe:** `Stopwatch` mutates `start_nanos`, `accumulated_nanos`, and `running_flag` without synchronization. Use one instance per thread or guard shared access.
- Use **`Stopwatch`** when you want pause/resume accumulation or convenient `elapsed_millis()` / `elapsed_nanos()` reads.
- Use **[`Instant`](Instant.md)** when you want an immutable timestamp marker or deadline arithmetic (`start + timeout`).

> [!WARNING]
> Each call to `elapsed()` reads the current steady clock when running. Calling `elapsed()` followed by `elapsed_millis()` reads the clock **twice** and may return slightly inconsistent values—capture `Duration d = watch.elapsed();` once and inspect `d.to_nanoseconds()` / `d.to_milliseconds()` instead.

## Declaration

```solix
public class Stopwatch
```

## Constructor & Static Factory

### `Stopwatch()`

Creates a stopped stopwatch with `accumulated_nanos = 0L` and `is_running() == false`.

### `static Stopwatch start_new()`

Creates a new `Stopwatch`, starts it immediately, and returns it. Equivalent to `Stopwatch w = new Stopwatch(); w.start();`.

## Control Methods

- **`void start()`** — Starts or resumes measuring elapsed time. If already running (`is_running() == true`), this is a **no-op** (does not reset the current segment).
- **`void stop()`** — Pauses measuring and adds the elapsed nanoseconds since the last `start()` to `accumulated_nanos`. If already stopped, this is a **no-op**.
- **`void reset()`** — Stops the stopwatch and zeroes `accumulated_nanos` and `start_nanos`.
- **`void restart()`** — Calls `reset()` followed by `start()`, resetting elapsed time to zero and immediately resuming measurement.

## Inspection Methods

- **`bool is_running()`** — Returns `true` if the stopwatch is currently actively accumulating time, or `false` if stopped/reset.
- **`Duration elapsed()`** — Returns the total accumulated [`Duration`](Duration.md) across all completed segments plus the current active segment if running.
- **`int64 elapsed_nanos()`** — Returns `this.elapsed().to_nanoseconds()`.
- **`int64 elapsed_millis()`** — Returns `this.elapsed().to_milliseconds()` (truncated toward zero).

## Thread Sleep Utility

### `static void sleep(int64 milliseconds)`

Blocks the **current thread** for at least `milliseconds` milliseconds via `std::thread::sleep`.

- **Parameters:** `milliseconds` — Sleep duration in milliseconds. Values `<= 0L` return immediately without sleeping.
- **Behavior:** Actual sleep time may slightly exceed `milliseconds` depending on OS timer resolution and scheduler load.

## Example

```solix
import solix.time.Duration;
import solix.time.Stopwatch;

public class StopwatchDemo {
    public static void main() {
        Stopwatch watch = Stopwatch::start_new();
        Stopwatch::sleep(20L);
        watch.stop();                    // pause accumulation

        Stopwatch::sleep(50L);           // not counted!

        watch.start();                   // resume accumulation
        Stopwatch::sleep(15L);
        watch.stop();

        Duration total = watch.elapsed();
        int64 ms = total.to_milliseconds(); // ~35L (excludes the 50ms pause)

        watch.restart();                 // zero and start fresh
    }
}
```
