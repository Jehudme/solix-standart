# `Once`

> [!NOTE]
> Package: `solix.sync` · Source: `src/sync/Once.slx`

## Overview

`Once` ensures that a one-shot initialization callback runs at most once across any number of threads. It combines a lock-free `Atomic<bool>` fast path (`completed`) with a `Mutex<bool>` slow path (`init_lock`) so subsequent callers return immediately after initialization completes without acquiring a lock.

- **Blocking vs. non-blocking:** If multiple threads call `call_once` concurrently before completion, one thread acquires `init_lock` and executes `init_fn()` while the others block until it finishes. Once completed, `call_once` returns immediately without blocking. `is_completed()` is always lock-free and non-blocking.
- **Thread safety:** Fully thread-safe.
- **Lifecycle / cleanup:** Reusable for repeated checks after completion; holds no OS handles to close.
- **Exception caveat:** In `src/sync/Once.slx`, `completed` is set to `true` only *after* `init_fn()` returns normally, and `guard.unlock()` is not inside a `finally` block. If `init_fn()` throws, initialization is not marked completed (and lock release depends on `WriteLock` scope cleanup).

> [!TIP]
> If your one-time initializer produces a value that callers need to retrieve later, use [`OnceLock<T>`](OnceLock.md) instead of pairing `Once` with a separate global variable.

## Class `Once`

```solix
public class Once
```

### Public Constructor

#### `Once()`

```solix
public Once()
```

Creates a new uncompleted `Once` gate.

### Public Methods

#### `call_once`

```solix
public void call_once(void(*)() init_fn)
```

Executes `init_fn` if this `Once` has not yet completed; otherwise returns immediately without invoking `init_fn`.

- **Parameters:**
  - `init_fn` — Zero-argument callback to run exactly once. Must not be `null`.
- **Throws:** `ArgumentNullException` (`"init_fn"`) if `init_fn` is `null` (checked even if already completed).

#### `is_completed`

```solix
public bool is_completed()
```

Checks whether `call_once` has finished successfully via a lock-free atomic load.

- **Returns:** `true` if `init_fn` has completed; `false` otherwise.

## Example

```solix
import solix.sync.Once;

Once init = new Once();

init.call_once(() => {
    // Runs exactly once even under contention
});

bool done = init.is_completed(); // true
```
