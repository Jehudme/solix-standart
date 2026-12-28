# `solix.sync`

High-level thread synchronization and concurrency primitives built on Solix's built-in `Thread`, `Mutex<T>`, `Atomic<T>`, and `ConditionVariable`.

## Modules

| Module | Public Declarations | Description |
| :--- | :--- | :--- |
| [`Barrier`](Barrier.md) | `Barrier` | Reusable cyclic rendezvous barrier coordinating a fixed number of threads across phases. |
| [`Channel`](Channel.md) | `Channel<T>` | Thread-safe bounded or unbounded MPMC FIFO queue with graceful `close()` and draining. |
| [`Once`](Once.md) | `Once` | One-shot initialization gate ensuring a callback executes at most once. |
| [`OnceLock`](OnceLock.md) | `OnceLock<T>` | Thread-safe single-assignment lazy cell supporting `get_or_init`, `get`, and `set`. |
| [`Semaphore`](Semaphore.md) | `Semaphore` | Counting semaphore with blocking, non-blocking, and timed permit acquisition. |
| [`ThreadPool`](ThreadPool.md) | `ThreadPool` | Fixed-size worker pool with task exception isolation, custom error hooks, and graceful/immediate shutdown. |

> [!TIP]
> All classes in `solix.sync` are thread-safe by design. Remember to call `close()` on [`Channel`](Channel.md) to wake blocked consumers and `shutdown()` + `await_termination()` on [`ThreadPool`](ThreadPool.md) so worker threads exit cleanly.
