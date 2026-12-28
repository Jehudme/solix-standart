# 07. Concurrency & Synchronization (`solix.sync`)

> [!TIP]
> Build safe multithreaded programs using `Channel<T>` for message passing, `ThreadPool` for bounded task execution, `Semaphore` for throttling, `Barrier` for phased workers, and `Once`/`OnceLock<T>` for lazy initialization.

## 1. Message Passing with `Channel<T>`

```solix
package guide.sync_demo;

import solix.core.Optional;
import solix.io.Console;
import solix.sync.Channel;

public class Main {
    public static int32 main() {
        Channel<int32> jobs = new Channel<int32>(4);
        jobs.send(42);
        jobs.close();

        Optional<int32> next_job = jobs.recv();
        if (next_job.is_present()) {
            Console::println("job=" + next_job.get());
        }
        return 0;
    }
}
```

**Expected Output:**
```text
job=42
```

## 2. Bounded Work with `ThreadPool`

- Submit `void(*)()` tasks via `pool.submit(...)`.
- Attach `pool.set_on_task_error(handler)` to capture exceptions thrown inside worker tasks cleanly.
- Always call `pool.shutdown()` followed by `pool.await_termination(timeout_ms)` before exiting so in-flight jobs finish predictably.

## 3. Coordination Helpers

- **`Semaphore`** — limits concurrent access with counting permits (`acquire`, `try_acquire`, `try_acquire_for`, `release`).
- **`Barrier`** — synchronizes `party_count` threads across reusable phases (`wait`).
- **`Once` / `OnceLock<T>`** — guarantees initialization runs exactly once across racing threads (`call_once`, `get_or_init`).

> [!WARNING]
> Calling `send()` on a full bounded `Channel<T>` blocks until a receiver drains an item or the channel closes; use `try_send()` when backpressure should fail fast instead of blocking.

See the complete [Sync API Reference](../api/sync/README.md).
