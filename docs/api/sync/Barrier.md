# `Barrier`

> [!NOTE]
> Package: `solix.sync` · Source: `src/sync/Barrier.slx`

## Overview

`Barrier` is a reusable cyclic synchronization primitive that blocks a fixed number of threads (`party_count`) until every thread has called `wait()`. When the final thread arrives, it increments an internal generation counter, resets `remaining` to `party_count`, wakes all waiting threads with `notify_all()`, and returns `0`. Earlier arrivals wait in a `while (local_gen == st.generation)` loop—protecting against spurious wakeups—and return their countdown arrival index.

- **Blocking vs. non-blocking:** `wait()` blocks the calling thread until all `party_count` threads arrive in the current generation. There is no `try_wait` or timed wait.
- **Thread safety:** Fully thread-safe; internal state (`BarrierState`, package-private) is protected by `Mutex<BarrierState>` and a `ConditionVariable`.
- **Lifecycle / cleanup:** Automatically reusable across multiple consecutive phases without resetting. No explicit close or destroy method is required.
- **No poison/abort state:** If fewer than `party_count` threads ever reach `wait()` (for example, because one thread threw an exception before calling `wait()`), the remaining threads block indefinitely.

> [!WARNING]
> Ensure every participating thread reaches `wait()` (or guard phase boundaries carefully) so an exception in one worker cannot deadlock the remaining `party_count - 1` threads forever.

## Class `Barrier`

```solix
public class Barrier
```

### Public Constructor

#### `Barrier(int32)`

```solix
public Barrier(int32 party_count)
```

Creates a cyclic barrier requiring `party_count` threads to arrive before releasing each phase.

- **Parameters:**
  - `party_count` — Number of threads that must call `wait()` to trip the barrier. Must be strictly positive (`> 0`).
- **Throws:** `IllegalArgumentException` (`"Barrier party count must be positive."`, parameter `"party_count"`) if `party_count <= 0`.

### Public Methods

#### `wait`

```solix
public int32 wait()
```

Blocks until all `party_count` threads have entered the current barrier generation, then releases all of them together and prepares the barrier for the next phase.

- **Returns:** A countdown arrival index in `[0, party_count - 1]`. The **last** thread to arrive (the leader that trips the barrier) receives `0`; the first thread to arrive receives `party_count - 1`.
- **Edge cases:** With `party_count == 1`, `wait()` immediately advances the generation and returns `0` without blocking.

> [!TIP]
> Check `if (barrier.wait() == 0)` to elect a single leader thread to perform once-per-phase work (such as aggregating results or advancing a simulation step).

## Example

```solix
import solix.sync.Barrier;

Barrier bar = new Barrier(4);
Thread[] workers = new Thread[4];

for (int32 i = 0; i < 4; i = i + 1) {
    workers[i] = new Thread(() => {
        // Phase 1 work...
        int32 arrival = bar.wait();
        if (arrival == 0) {
            // Exactly one thread runs this per phase
        }
        // Phase 2 work...
        bar.wait();
    });
    workers[i].start();
}

for (int32 i = 0; i < 4; i = i + 1) {
    workers[i].join();
}
```
