# `Channel`

> [!NOTE]
> Package: `solix.sync` · Source: `src/sync/Channel.slx`

## Overview

`Channel<T>` is a thread-safe, multi-producer multi-consumer (MPMC) FIFO queue supporting both **unbounded** mode (default constructor, `capacity == 0`) and **bounded** mode (`capacity > 0`). It is backed by `solix.collections.Queue<T>`, a `Mutex<bool>` tracking the closed flag and synchronizing queue access, and two `ConditionVariable`s (`not_empty` and `not_full`).

- **Blocking vs. non-blocking:**
  - `send` blocks when the channel is bounded and full until space opens or the channel is closed.
  - `recv` blocks when the channel is empty and open until an item arrives or the channel is closed.
  - `try_send` and `try_recv` never block.
- **Thread safety:** Fully thread-safe for arbitrary concurrent producers and consumers.
- **Lifecycle / closing semantics:**
  - `close()` is idempotent and wakes **all** waiting senders (`not_full.notify_all()`) and receivers (`not_empty.notify_all()`).
  - Sending after `close()` (including a sender already blocked in `send()` when `close()` is called) throws `InvalidOperationException`.
  - Receiving after `close()` **drains all remaining buffered items** first; only once the buffer is empty **and** closed does `recv()` return an empty `Optional<T>`.

> [!NOTE]
> In unbounded mode (`new Channel<T>()`), `send` never blocks on capacity, and `size()` can grow without limit if producers outpace consumers.

> [!WARNING]
> Always call `close()` once all producers finish so consumer threads blocked in `recv()` wake up and exit instead of deadlocking forever.

## Class `Channel<T>`

```solix
public class Channel<T>
```

### Public Constructors

#### `Channel()`

```solix
public Channel()
```

Creates an **unbounded** FIFO channel (`capacity = 0`).

#### `Channel(int32)`

```solix
public Channel(int32 capacity)
```

Creates a **bounded** FIFO channel that holds at most `capacity` items before `send` blocks and `try_send` returns `false`.

- **Parameters:**
  - `capacity` — Maximum number of queued items. Must be strictly positive (`> 0`).
- **Throws:** `IllegalArgumentException` (`"Channel capacity must be positive."`, parameter `"capacity"`) if `capacity <= 0`.

### Public Methods

#### `send`

```solix
public void send(T item)
```

Enqueues `item`, blocking while the channel is open, bounded, and at capacity.

- **Parameters:**
  - `item` — Value to send through the channel.
- **Throws:** `InvalidOperationException` (`"Cannot send on a closed Channel."`) if the channel is already closed or is closed while the caller is blocked waiting for buffer space.

#### `try_send`

```solix
public bool try_send(T item)
```

Attempts to enqueue `item` without blocking.

- **Parameters:**
  - `item` — Value to send.
- **Returns:** `true` if `item` was enqueued; `false` if the channel is closed or (when bounded) full. Never throws on a closed channel.

#### `recv`

```solix
public Optional<T> recv()
```

Dequeues the next item in FIFO order, blocking if the buffer is empty and the channel is still open.

- **Returns:** An `Optional<T>` containing the received item, or an empty `Optional<T>` once the channel is **both** closed and drained.

#### `try_recv`

```solix
public Optional<T> try_recv()
```

Attempts to dequeue the next item without blocking.

- **Returns:** An `Optional<T>` containing the dequeued item, or an empty `Optional<T>` if the buffer is currently empty (whether open or closed).

#### `close`

```solix
public void close()
```

Marks the channel as closed and wakes all threads blocked in `send()` or `recv()`. Subsequent calls are no-ops. Buffered items remain readable until drained.

#### `is_closed`

```solix
public bool is_closed()
```

Returns whether `close()` has been called on this channel (read under `read_lock()`).

- **Returns:** `true` if closed; `false` otherwise.

#### `size`

```solix
public int32 size()
```

Returns a point-in-time snapshot of the number of buffered items currently waiting in the queue (read under `read_lock()`).

- **Returns:** Current queued item count (`>= 0`).

## Example

```solix
import solix.core.Optional;
import solix.sync.Channel;

Channel<int32> ch = new Channel<int32>(8);

Thread producer = new Thread(() => {
    for (int32 i = 1; i <= 5; i = i + 1) {
        ch.send(i);
    }
    ch.close();
});
producer.start();

while (true) {
    Optional<int32> msg = ch.recv();
    if (!msg.is_present()) {
        break; // closed and drained
    }
    int32 value = msg.get();
}
producer.join();
```
