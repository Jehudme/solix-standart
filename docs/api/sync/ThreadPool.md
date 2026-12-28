# `ThreadPool`

> [!NOTE]
> Package: `solix.sync` · Source: `src/sync/ThreadPool.slx`

## Overview

`ThreadPool` executes submitted zero-argument callbacks (`void(*)()`) across a fixed set of named worker threads (`"solix-pool-0"`, `"solix-pool-1"`, ...). Internal helper classes `PoolTask` and `ThreadPoolState` are package-private and not part of the public API.

- **Blocking vs. non-blocking:**
  - `submit`, `shutdown`, `shutdown_now`, `is_shutdown`, and `is_terminated` do not wait for tasks to finish (though they acquire `pool_lock` briefly).
  - `await_termination()` blocks until every worker thread has been joined.
  - `await_termination(timeout_ms)` blocks up to `timeout_ms` ms using a monotonic `Instant::now()` deadline, returning `false` on timeout while leaving workers running.
- **Thread safety:** Fully thread-safe for concurrent submissions and status checks. **Exception:** `set_on_task_error` assigns the handler field without acquiring `pool_lock`, so configure it before submitting tasks for predictable visibility.
- **Task exception isolation:**
  - If a submitted task throws a standard `Exception`, the worker thread catches it, keeps running, and forwards `ex.get_message()` to the registered `on_task_error` handler (or to `solix.io.Console::error` if no handler is set).
  - If the custom `on_task_error` handler itself throws an `Exception`, `ThreadPool` catches it and logs it via `Console::error`.
  - If a worker catches `ThreadInterruptedException` (while waiting for work or running a task), it sets `stop_immediately = true`, wakes all workers, decrements `active_workers`, and exits—terminating the pool.
- **Startup failure rollback:** If starting worker `idx` throws an exception inside the constructor, `init_pool` signals all already-started workers (`0..idx-1`) to stop immediately, joins them, and rethrows the exception.
- **Lifecycle / cleanup:** Always call `shutdown()` (drains queued tasks) or `shutdown_now()` (clears pending tasks and requests stop on workers), followed by `await_termination(...)`, before dropping the pool. There is no destructor to auto-shutdown workers.

> [!WARNING]
> Submitting a task after `shutdown()` or `shutdown_now()` throws `InvalidOperationException`. Unhandled `ThreadInterruptedException` inside a task triggers an immediate shutdown of the **entire** pool, not just that worker.

> [!TIP]
> Register `set_on_task_error(...)` immediately after constructing `ThreadPool`—before calling `submit(...)`—so every worker sees the handler consistently and failures are never silently missed.

## Class `ThreadPool`

```solix
public class ThreadPool
```

### Public Constructors

#### `ThreadPool()`

```solix
public ThreadPool()
```

Creates a pool sized to `Thread::hardware_concurrency()`, falling back to `2` workers if the runtime reports `<= 0`.

#### `ThreadPool(int32)`

```solix
public ThreadPool(int32 num_workers)
```

Creates a pool with exactly `num_workers` eagerly started worker threads.

- **Parameters:**
  - `num_workers` — Number of worker threads to spawn. Must be strictly positive (`> 0`).
- **Throws:** `IllegalArgumentException` (`"ThreadPool worker count must be positive."`, parameter `"num_workers"`) if `num_workers <= 0`; rethrows any exception raised while starting a worker after cleaning up already-started threads.

### Public Methods

#### `set_on_task_error`

```solix
public void set_on_task_error(void(*)(string) handler)
```

Installs (or clears with `null`) the callback invoked when a submitted task throws an uncaught `Exception`.

- **Parameters:**
  - `handler` — Callback receiving `ex.get_message()`, or `null` to restore default logging via `solix.io.Console::error("[ThreadPool] uncaught task exception: " + message)`.

#### `submit`

```solix
public void submit(void(*)() task)
```

Enqueues a task for execution by the next available worker thread (FIFO order).

- **Parameters:**
  - `task` — Zero-argument callback to execute. Must not be `null`.
- **Throws:**
  - `ArgumentNullException` (`"task"`) if `task` is `null`.
  - `InvalidOperationException` (`"Cannot submit task to a shut-down ThreadPool."`) if `shutdown()` or `shutdown_now()` has already been called (or `stop_immediately` was triggered).

#### `shutdown`

```solix
public void shutdown()
```

Initiates an orderly shutdown: rejects new submissions, wakes idle workers, and allows all previously queued tasks to finish before workers exit. Idempotent.

#### `shutdown_now`

```solix
public void shutdown_now()
```

Initiates an immediate shutdown: marks the pool shut down, sets `stop_immediately = true`, **clears all unstarted queued tasks**, wakes all workers, and calls `request_stop()` on every worker thread.

#### `await_termination()`

```solix
public void await_termination()
```

Joins every worker thread in order, blocking indefinitely until all workers have exited.

> [!NOTE]
> Calling `await_termination()` without first calling `shutdown()` or `shutdown_now()` will block forever (unless a worker terminates via `ThreadInterruptedException`).

#### `await_termination(int64)`

```solix
public bool await_termination(int64 timeout_ms)
```

Waits up to `timeout_ms` milliseconds for `active_workers` to reach `0`, measured with a monotonic `Instant::now()` deadline. When `active_workers == 0`, joins all worker threads before returning `true`.

- **Parameters:**
  - `timeout_ms` — Maximum time to wait in milliseconds.
- **Returns:** `true` if all workers terminated and were joined within `timeout_ms`; `false` if the deadline expired with workers still active.

#### `is_shutdown`

```solix
public bool is_shutdown()
```

Returns whether `shutdown()` or `shutdown_now()` has been requested (read under `read_lock()`).

- **Returns:** `true` if shutdown was requested; `false` otherwise.

#### `is_terminated`

```solix
public bool is_terminated()
```

Returns `true` if shutdown or immediate stop has been requested **and** `active_workers <= 0`.

- **Returns:** `true` when all workers have stopped after shutdown; `false` otherwise.

## Example

```solix
import solix.core.Exception;
import solix.io.Console;
import solix.sync.ThreadPool;

Atomic<int32> completed = new Atomic<int32>(0);
ThreadPool pool = new ThreadPool(4);
pool.set_on_task_error((string msg) => {
    Console::error("Task failed: " + msg);
});

pool.submit(() => {
    completed.fetch_add(1);
});
pool.submit(() => {
    throw new Exception("isolated failure"); // does not kill worker
});

pool.shutdown();
bool clean = pool.await_termination(2000L);
```
