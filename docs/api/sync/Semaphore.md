# `Semaphore`

> [!NOTE]
> Package: `solix.sync` · Source: `src/sync/Semaphore.slx`

## Overview

`Semaphore` is a thread-safe counting semaphore backed by `Mutex<int32>` and a `ConditionVariable`. It controls concurrent access to a bounded pool of resources or limits in-flight concurrency by tracking an integer permit count.

- **Blocking vs. non-blocking:**
  - `acquire()` blocks until at least one permit is available.
  - `try_acquire()` never blocks.
  - `try_acquire_for(timeout_ms)` blocks until a permit is available or the wait times out.
  - `release(...)` and `available_permits()` acquire the lock briefly and never wait on other threads.
- **Thread safety:** Fully thread-safe.
- **Lifecycle / cleanup:** Holds no OS handles to close. Permits are not bound to an owning thread, so any thread may call `release()` even if another thread called `acquire()`.
- **Wakeup behavior:** `release(1)` calls `notify_one()`, while `release(count)` with `count > 1` calls `notify_all()`.
- **No upper bound:** `Semaphore` does not enforce a maximum permit count; calling `release()` more times than `acquire()` increases `available_permits()` above `initial_permits` (and `int32` overflow is unchecked).

> [!WARNING]
> In `src/sync/Semaphore.slx`, `try_acquire_for(timeout_ms)` loops on `while (guard.get() <= 0)` and passes the original `timeout_ms` to `wait_for` on every iteration without subtracting elapsed time. Under repeated spurious wakeups or contention where another thread consumes the permit first, total wait time may exceed `timeout_ms`.

## Class `Semaphore`

```solix
public class Semaphore
```

### Public Constructor

#### `Semaphore(int32)`

```solix
public Semaphore(int32 initial_permits)
```

Creates a semaphore starting with `initial_permits` available permits.

- **Parameters:**
  - `initial_permits` — Initial permit count. May be `0` (e.g., for signaling) or positive. Must not be negative.
- **Throws:** `IllegalArgumentException` (`"Semaphore permits cannot be negative."`, parameter `"initial_permits"`) if `initial_permits < 0`.

### Public Methods

#### `acquire`

```solix
public void acquire()
```

Acquires a single permit, blocking until `available_permits() > 0`. Decrements the permit count by `1`.

#### `try_acquire`

```solix
public bool try_acquire()
```

Attempts to acquire a single permit immediately without blocking.

- **Returns:** `true` if a permit was acquired (count decremented); `false` if no permits were available.

#### `try_acquire_for`

```solix
public bool try_acquire_for(int64 timeout_ms)
```

Attempts to acquire a single permit, waiting up to approximately `timeout_ms` milliseconds on the condition variable if none are immediately available.

- **Parameters:**
  - `timeout_ms` — Wait duration in milliseconds per condition wait cycle.
- **Returns:** `true` if a permit was acquired; `false` if the wait timed out while no permits were available.

#### `release()`

```solix
public void release()
```

Releases `1` permit and notifies one waiting thread. Equivalent to `release(1)`.

#### `release(int32)`

```solix
public void release(int32 count)
```

Adds `count` permits to the semaphore. Calls `notify_one()` when `count == 1`, or `notify_all()` when `count > 1`.

- **Parameters:**
  - `count` — Number of permits to return. Must be strictly positive (`> 0`).
- **Throws:** `IllegalArgumentException` (`"Release count must be positive."`, parameter `"count"`) if `count <= 0`.

#### `available_permits`

```solix
public int32 available_permits()
```

Returns a point-in-time snapshot of the currently available permits (read under `read_lock()`).

- **Returns:** Current permit count.

## Example

```solix
import solix.sync.Semaphore;

Semaphore sem = new Semaphore(2);

if (sem.try_acquire_for(50L)) {
    try {
        // At most 2 threads execute here concurrently
    } finally {
        sem.release();
    }
}
```
