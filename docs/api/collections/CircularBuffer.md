# `CircularBuffer`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/CircularBuffer.slx`

## Overview

`CircularBuffer<T>` is a **fixed-capacity, overwriting** FIFO ring buffer. Memory is allocated once at construction and never grows. When writing to a full buffer, the **oldest** element at the head is silently overwritten and both cursors advance.

### Complexity

| Operation | Time | Space | Notes |
| :--- | :--- | :--- | :--- |
| `capacity`, `size`, `is_empty`, `is_full`, `get` | $O(1)$ | $O(1)$ | Logical index `0` is the oldest element |
| `write`, `add` | $O(1)$ | $O(1)$ | Overwrites oldest element when `is_full()` |
| `read`, `peek` | $O(1)$ | $O(1)$ | `read` clears the consumed slot to `default(T)` |
| `contains`, `remove` | $O(n)$ | $O(1)$ | `remove` shifts newer elements left |
| `clear` | $O(\text{capacity})$ | $O(1)$ | Zeroes every slot in the backing array |
| `to_array` | $O(n)$ | $O(n)$ | Oldest-to-newest snapshot |

**When to choose `CircularBuffer<T>` over siblings:**
- Use `CircularBuffer<T>` for bounded telemetry streams, rolling log buffers, moving-average windows, or fixed-memory audio/event rings where dropping the oldest item is desired.
- Use [`Deque<T>`](Deque.md) or [`Queue<T>`](Queue.md) when you cannot lose data and want the container to grow dynamically.

---

## Class `CircularBufferIterator<T>`

```solix
public class CircularBufferIterator<T> implements IIterator<T>
```

Forward iterator traversing from the oldest element (`0`) to the newest (`size() - 1`) via `buffer_reference.get(current_offset)`.

### Constructors

#### `CircularBufferIterator(CircularBuffer<T> buffer_ref)`
```solix
public CircularBufferIterator(CircularBuffer<T> buffer_ref)
```
Creates an iterator starting at logical offset `0` (oldest item).

### Public Methods

#### `has_next()`
```solix
public bool has_next()
```
Returns `current_offset < buffer_reference.size()`.

#### `next()`
```solix
public T next()
```
Returns the element at the current logical offset and advances by `1`.
- **Throws:** `NoSuchElementException("Iterator exhausted")` if `!has_next()`.

> [!WARNING]
> `CircularBufferIterator<T>` reads live from the buffer. Calling `write`, `read`, or `remove` during iteration shifts logical offsets and can skip or duplicate elements.

---

## Class `CircularBuffer<T>`

```solix
public class CircularBuffer<T> implements ICollection<T>, IIterable<T>, IStringable
```

### Constructors

#### `CircularBuffer(int32 fixed_capacity)`
```solix
public CircularBuffer(int32 fixed_capacity)
```
Allocates a fixed-size buffer holding at most `max(1, fixed_capacity)` elements. Values `< 1` (including `0` and negative values) are clamped silently to `1` without throwing.

### Public Methods

#### `capacity()`
```solix
public int32 capacity()
```
Returns the fixed maximum number of elements the buffer can hold (`storage.length`).

#### `size()`
```solix
public int32 size()
```
Returns the current number of stored elements (`0 <= size() <= capacity()`).

#### `is_empty()`
```solix
public bool is_empty()
```
Returns `size() == 0`.

#### `is_full()`
```solix
public bool is_full()
```
Returns `size() == capacity()`. When `true`, the next `write` / `add` will overwrite the oldest element.

#### `clear()`
```solix
public void clear()
```
Writes `default(T)` into every slot of the backing array and resets cursors and count to `0`.

#### `write(T item)` / `add(T item)`
```solix
public void write(T item)
public void add(T item)
```
Appends `item` at the tail cursor. If the buffer is already full, overwrites the oldest item at `head_cursor` and advances both `head_cursor` and `tail_cursor` modulo `capacity()`, keeping `size()` unchanged. `add` is an alias for `write`.

> [!WARNING]
> `write` and `add` **never throw or reject** on overflow—they silently discard the oldest element. Check `is_full()` first if you must detect or prevent data loss.

#### `read()`
```solix
public T read()
```
Removes and returns the oldest element, writes `default(T)` into the vacated slot, advances `head_cursor`, and decrements `size()`.
- **Throws:** `NoSuchElementException("CircularBuffer is empty")` if empty.

#### `peek()`
```solix
public T peek()
```
Returns the oldest element without removing it.
- **Throws:** `NoSuchElementException("CircularBuffer is empty")` if empty.

#### `get(int32 index)`
```solix
public T get(int32 index)
```
Returns the element at logical index `index` (`0` = oldest, `size() - 1` = newest).
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index >= size()`.

#### `contains(T item)`
```solix
public bool contains(T item)
```
Scans logical indices `0..size()-1` using `Collections::are_equal<T>` and returns `true` if present.

#### `remove(T item)`
```solix
public bool remove(T item)
```
Removes the oldest element equal to `item`, shifts newer elements left by one logical slot, clears the vacated tail slot to `default(T)`, and returns `true`. Returns `false` if no match exists.

#### `to_array()`
```solix
public T[] to_array()
```
Returns a new array of length `size()` ordered from oldest to newest.

#### `iterator()`
```solix
public IIterator<T> iterator()
```
Returns a `CircularBufferIterator<T>` ordered from oldest to newest.

#### `to_string()`
```solix
public String to_string()
```
Formats elements oldest-to-newest via `Collections::to_string<T>(this)`.

## Example

```solix
import solix.collections.CircularBuffer;

CircularBuffer<int32> ring = new CircularBuffer<int32>(3);
ring.write(1);
ring.write(2);
ring.write(3);
ring.write(4);              // overwrites 1 -> buffer holds [2, 3, 4]

int32 oldest = ring.read(); // 2
int32 newest = ring.get(1); // 4
```
