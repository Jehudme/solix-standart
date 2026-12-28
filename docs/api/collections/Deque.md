# `Deque`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/Deque.slx`

## Overview

`Deque<T>` (double-ended queue) is backed by a dynamically resizable circular array buffer implementing `IDeque<T>`. Unlike [`List<T>`](List.md), it supports $O(1)$ amortized insertion and removal at **both** ends without shifting elements. Unlike [`LinkedList<T>`](LinkedList.md), it avoids per-node heap allocations and supports $O(1)$ logical indexing via `get(index)`.

### Complexity

| Operation | Time | Space | Notes |
| :--- | :--- | :--- | :--- |
| `size`, `is_empty`, `get` | $O(1)$ | $O(1)$ | Logical slot `(head_index + index) % buffer.length` |
| `add_first`, `add_last`, `push_front`, `push_back`, `add` | $O(1)$ amortized / $O(n)$ worst | $O(1)$ amortized | Doubles buffer when full; max capacity `1073741824` |
| `remove_first`, `remove_last`, `pop_front`, `pop_back`, `peek_first`, `peek_last` | $O(1)$ | $O(1)$ | Clears removed slot to `default(T)` |
| `contains`, `remove(item)` | $O(n)$ | $O(1)$ | `remove` shifts subsequent elements left |
| `clear` | $O(\text{capacity})$ | $O(1)$ | Zeroes the entire backing buffer array |
| `to_array` | $O(n)$ | $O(n)$ | Front-to-back snapshot |

**When to choose `Deque<T>` over siblings:**
- Use `Deque<T>` for sliding windows, BFS queues, undo buffers, or any workload touching both front and back.
- Use [`Queue<T>`](Queue.md) if you want a narrower FIFO-only API (it wraps `Deque<T>` directly).
- Use [`CircularBuffer<T>`](CircularBuffer.md) if the container must stay fixed-size and overwrite the oldest element when full.

---

## Class `DequeIterator<T>`

```solix
public class DequeIterator<T> implements IIterator<T>
```

Forward iterator visiting elements from front (`0`) to back (`size() - 1`) via `deque_reference.get(current_offset)`.

### Constructors

#### `DequeIterator(Deque<T> deque_ref)`
```solix
public DequeIterator(Deque<T> deque_ref)
```
Creates an iterator starting at logical offset `0` of `deque_ref`.

### Public Methods

#### `has_next()`
```solix
public bool has_next()
```
Returns `current_offset < deque_reference.size()`.

#### `next()`
```solix
public T next()
```
Returns the element at the current logical offset and increments the offset by `1`.
- **Throws:** `NoSuchElementException("Iterator exhausted")` if `!has_next()`.

> [!WARNING]
> `DequeIterator<T>` reads live from the underlying `Deque<T>`. Pushing to or removing from the front shifts logical offsets for every element, causing skipped or duplicated items if done mid-iteration.

---

## Class `Deque<T>`

```solix
public class Deque<T> implements IDeque<T>, ICollection<T>, IIterable<T>, IStringable
```

### Public Fields

| Field | Type | Description |
| :--- | :--- | :--- |
| `buffer` | `T[]` | Backing circular storage array. |
| `head_index` | `int32` | Physical index of the front element. |
| `tail_index` | `int32` | Physical index where the next back element will be written. |
| `count` | `int32` | Number of active elements in the deque. |

> [!WARNING]
> All four backing fields are `public`. Directly altering them can corrupt ring-buffer wraparound math (`head_index`, `tail_index`, `count`).

### Constructors

#### `Deque()`
```solix
public Deque()
```
Creates an empty deque with initial buffer capacity `16`.

#### `Deque(int32 initial_capacity)`
```solix
public Deque(int32 initial_capacity)
```
Creates an empty deque with initial buffer capacity `max(4, initial_capacity)`. Values less than `4` (including negative numbers) are clamped up to `4` without throwing.

### Capacity & Lifecycle Methods

#### `size()`
```solix
public int32 size()
```
Returns `count`.

#### `is_empty()`
```solix
public bool is_empty()
```
Returns `count == 0`.

#### `clear()`
```solix
public void clear()
```
Writes `default(T)` into every slot of `buffer[0..buffer.length-1]` and resets `head_index`, `tail_index`, and `count` to `0`.

> [!NOTE]
> `clear()` loops over the entire allocated `buffer.length` ($O(\text{capacity})$), not just `count`, and retains the current buffer capacity without shrinking.

### Double-Ended Operations

When an insertion runs while `count == buffer.length`, the internal `ensure_capacity()` method allocates a buffer of size `buffer.length * 2` and linearizes elements starting at index `0`. If `buffer.length >= 1073741824`, it throws `OutOfMemoryException("Deque maximum capacity exceeded")`.

#### `add_first(T item)` / `push_front(T item)`
```solix
public void add_first(T item)
public void push_front(T item)
```
Inserts `item` at the front by decrementing `head_index` modulo `buffer.length`. `push_front` is an alias for `add_first`.
- **Throws:** `OutOfMemoryException` if the deque cannot grow further.

#### `add_last(T item)` / `push_back(T item)` / `add(T item)`
```solix
public void add_last(T item)
public void push_back(T item)
public void add(T item)
```
Inserts `item` at the back and advances `tail_index` modulo `buffer.length`. `push_back` and `add` are aliases for `add_last`.
- **Throws:** `OutOfMemoryException` if the deque cannot grow further.

#### `remove_first()` / `pop_front()`
```solix
public T remove_first()
public T pop_front()
```
Removes and returns the front element, clears its slot to `default(T)`, and advances `head_index`.
- **Throws:** `NoSuchElementException("Deque is empty")` if empty.

#### `remove_last()` / `pop_back()`
```solix
public T remove_last()
public T pop_back()
```
Decrements `tail_index`, removes and returns the back element, and clears its slot to `default(T)`.
- **Throws:** `NoSuchElementException("Deque is empty")` if empty.

#### `peek_first()`
```solix
public T peek_first()
```
Returns the front element without removing it.
- **Throws:** `NoSuchElementException("Deque is empty")` if empty.

#### `peek_last()`
```solix
public T peek_last()
```
Returns the back element without removing it.
- **Throws:** `NoSuchElementException("Deque is empty")` if empty.

### Indexing, Search & Conversion

#### `get(int32 index)`
```solix
public T get(int32 index)
```
Returns the element at logical position `index` (`0` = front, `size() - 1` = back) in $O(1)$ time.
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index >= count`.

#### `contains(T item)`
```solix
public bool contains(T item)
```
Scans logical indices `0..count-1` using `Collections::are_equal<T>` and returns `true` if a match exists.

#### `remove(T item)`
```solix
public bool remove(T item)
```
Removes the first occurrence matching `item` (from front to back), shifts all subsequent elements one slot toward the front, clears the vacated tail slot to `default(T)`, and returns `true`. Returns `false` if no match was found.

#### `to_array()`
```solix
public T[] to_array()
```
Returns a new array of length `count` containing elements in front-to-back order.

#### `iterator()`
```solix
public IIterator<T> iterator()
```
Returns a new `DequeIterator<T>` over this deque.

#### `to_string()`
```solix
public String to_string()
```
Formats elements front-to-back via `Collections::to_string<T>(this)`.

## Example

```solix
import solix.collections.Deque;

Deque<int32> dq = new Deque<int32>();
dq.add_last(2);
dq.add_first(1);
dq.add_last(3);          // [1, 2, 3]

int32 mid = dq.get(1);   // 2
int32 a = dq.pop_front(); // 1
int32 b = dq.pop_back();  // 3
```
