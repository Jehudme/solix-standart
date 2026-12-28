# `Queue`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/Queue.slx`

## Overview

`Queue<T>` is a FIFO (first-in, first-out) queue implemented as a thin wrapper around [`Deque<T>`](Deque.md). It restricts the surface area to enqueue-at-back, dequeue-at-front, and peek-front semantics while inheriting `Deque<T>`'s resizable circular array buffer.

### Complexity

| Operation | Time | Space | Notes |
| :--- | :--- | :--- | :--- |
| `size`, `is_empty`, `peek`, `dequeue` | $O(1)$ | $O(1)$ | Delegates directly to `Deque<T>` |
| `enqueue`, `add` | $O(1)$ amortized / $O(n)$ worst | $O(1)$ amortized | Doubles capacity when full (max `1073741824`) |
| `contains`, `remove` | $O(n)$ | $O(1)$ | Linear scan / shift via `Deque<T>` |
| `clear` | $O(\text{capacity})$ | $O(1)$ | Zeroes the underlying `Deque<T>` buffer |
| `to_array` | $O(n)$ | $O(n)$ | Front-to-back snapshot |

**When to choose `Queue<T>` over siblings:**
- Choose `Queue<T>` for standard unbounded FIFO pipelines (BFS, task scheduling, buffering).
- Choose [`Deque<T>`](Deque.md) if you also need push/pop at both ends or random indexing via `get(index)`.
- Choose [`PriorityQueue<T>`](PriorityQueue.md) when items must leave in priority order rather than arrival order.
- Choose [`CircularBuffer<T>`](CircularBuffer.md) when capacity must remain fixed and overwrite old entries on overflow.

---

## Class `Queue<T>`

```solix
public class Queue<T> implements ICollection<T>, IIterable<T>, IStringable
```

### Constructors

#### `Queue()`
```solix
public Queue()
```
Creates an empty queue with default initial capacity `16` (via `new Deque<T>()`).

#### `Queue(int32 initial_capacity)`
```solix
public Queue(int32 initial_capacity)
```
Creates an empty queue with initial capacity `max(4, initial_capacity)` (clamped silently by `Deque<T>`; negative values do not throw).

### Public Methods

#### `size()`
```solix
public int32 size()
```
Returns the number of elements currently queued.

#### `is_empty()`
```solix
public bool is_empty()
```
Returns `true` if the queue contains no elements.

#### `clear()`
```solix
public void clear()
```
Removes all queued elements and zeroes the entire underlying `Deque<T>` buffer without shrinking its capacity.

#### `enqueue(T item)` / `add(T item)`
```solix
public void enqueue(T item)
public void add(T item)
```
Appends `item` to the back of the queue (`inner_deque.add_last(item)`). `add` satisfies `ICollection<T>` and is identical to `enqueue`.
- **Throws:** `OutOfMemoryException` if the underlying `Deque<T>` exceeds its maximum capacity (`1073741824`).

#### `dequeue()`
```solix
public T dequeue()
```
Removes and returns the element at the front of the queue (`inner_deque.remove_first()`).
- **Throws:** `NoSuchElementException` if empty.

> [!NOTE]
> Because `dequeue()` and `peek()` delegate straight to `Deque<T>`, the thrown `NoSuchElementException` carries the message `"Deque is empty"`.

#### `peek()`
```solix
public T peek()
```
Returns the front element without removing it (`inner_deque.peek_first()`).
- **Throws:** `NoSuchElementException` if empty.

#### `contains(T item)`
```solix
public bool contains(T item)
```
Returns `true` if an element matching `item` (per `Collections::are_equal<T>`) is currently queued.

#### `remove(T item)`
```solix
public bool remove(T item)
```
Removes the first matching element from front to back and returns `true`, or `false` if not found.

#### `to_array()`
```solix
public T[] to_array()
```
Returns a new array containing all elements in FIFO (front-to-back) order.

#### `iterator()`
```solix
public IIterator<T> iterator()
```
Returns a `DequeIterator<T>` traversing from front to back. Mutating the queue during iteration is unsafe.

#### `to_string()`
```solix
public String to_string()
```
Formats elements in front-to-back order via `Collections::to_string<T>(this)`.

## Example

```solix
import solix.collections.Queue;
import solix.core.String;

Queue<String> jobs = new Queue<String>();
jobs.enqueue(new String("parse"));
jobs.enqueue(new String("compile"));
jobs.enqueue(new String("link"));

String next = jobs.peek();     // "parse"
while (!jobs.is_empty()) {
    String current = jobs.dequeue();
}
```
