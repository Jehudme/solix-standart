# `OnceLock`

> [!NOTE]
> Package: `solix.sync` · Source: `src/sync/OnceLock.slx`

## Overview

`OnceLock<T>` is a thread-safe, single-assignment lazy initialization cell. It pairs an `Atomic<bool>` (`ready_flag`) with a `Mutex<bool>` (`init_lock`) protecting the stored `value_slot`. Because initialization state is tracked separately from the stored value, `T` may even store `null` (for reference types) as a valid initialized value.

- **Blocking vs. non-blocking:**
  - `get_or_init` blocks concurrent callers while the winning thread executes `init_fn()`. Once initialized, callers take a `read_lock()` after checking `ready_flag`.
  - `get()` returns an empty `Optional<T>` immediately if uninitialized, otherwise reads under `read_lock()`.
  - `set(val)` acquires `write_lock()` and writes only if still uninitialized.
  - `is_initialized()` is a lock-free atomic load.
- **Thread safety:** Fully thread-safe.
- **Lifecycle / cleanup:** Single-assignment (write-once); there is no `reset()` or `take()` method. No explicit cleanup required.
- **Exception caveat:** In `get_or_init`, `guard.set(true)` and `ready_flag.store(true)` execute only after `init_fn()` returns normally, and `wguard.unlock()` is not inside a `finally` block. Keep `init_fn` exception-safe or handle errors inside it.

> [!NOTE]
> `get_or_init` checks `init_fn == null` up front and throws `ArgumentNullException` even if the cell is already initialized.

## Class `OnceLock<T>`

```solix
public class OnceLock<T>
```

### Public Constructor

#### `OnceLock()`

```solix
public OnceLock()
```

Creates an empty, uninitialized `OnceLock<T>`.

### Public Methods

#### `get_or_init`

```solix
public T get_or_init(T(*)() init_fn)
```

Returns the stored value if already initialized; otherwise acquires the write lock, runs `init_fn()`, stores the result, marks the cell initialized, and returns it.

- **Parameters:**
  - `init_fn` — Zero-argument initializer invoked at most once. Must not be `null`.
- **Returns:** The initialized value of type `T`.
- **Throws:** `ArgumentNullException` (`"init_fn"`) if `init_fn` is `null`.

#### `get`

```solix
public Optional<T> get()
```

Returns the stored value if initialized without triggering initialization.

- **Returns:** An `Optional<T>` containing the value if initialized, or an empty `Optional<T>` otherwise.

#### `set`

```solix
public bool set(T val)
```

Attempts to initialize the cell with `val` if it has not already been initialized.

- **Parameters:**
  - `val` — Value to store.
- **Returns:** `true` if `val` was stored; `false` if the cell was already initialized (leaving the existing value unchanged).

#### `is_initialized`

```solix
public bool is_initialized()
```

Checks whether the cell has been initialized using a lock-free atomic load.

- **Returns:** `true` if initialized; `false` otherwise.

## Example

```solix
import solix.core.Optional;
import solix.sync.OnceLock;

OnceLock<int32> config_port = new OnceLock<int32>();

int32 port = config_port.get_or_init(() => {
    return 8080;
});

bool replaced = config_port.set(9090); // false (already initialized)
Optional<int32> current = config_port.get(); // Optional(8080)
```
