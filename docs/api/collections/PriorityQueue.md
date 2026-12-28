# `PriorityQueue`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/PriorityQueue.slx`

## Overview

`PriorityQueue<T>` is a **binary min-heap** backed by a [`List<T>`](List.md). By default, the smallest element (per `Collections::compare_values<T>`) has the highest priority and sits at the root. Supplying a custom comparator `int32(*)(T, T)` lets you define arbitrary priority ordering (including max-heaps by reversing the sign).

### Complexity

| Operation | Time | Space | Notes |
| :--- | :--- | :--- | :--- |
| `size`, `is_empty`, `peek` | $O(1)$ | $O(1)$ | Root is at heap index `0` |
| `enqueue`, `push` | $O(\log n)$ amortized / $O(n)$ worst on resize | $O(1)$ amortized | Appends to `List<T>` and sifts up |
| `dequeue`, `pop` | $O(\log n)$ | $O(1)$ | Swaps last element to root and sifts down |
| `contains` | $O(n)$ | $O(1)$ | Linear scan over internal heap array |
| `clear` | $O(n)$ | $O(1)$ | Clears backing `List<T>`; retains capacity |
| `to_array`, `for_each`, `to_string` | $O(n)$ | $O(n)$ / $O(1)$ | **Heap-array order** (not sorted) |

**When to choose `PriorityQueue<T>` over siblings:**
- Use `PriorityQueue<T>` for Dijkstra/A*, event schedulers, top-$k$ selection, or repeated min/max extraction where you do not need arbitrary deletion or sorted iteration.
- Use [`TreeSet<T>`](TreeSet.md) / [`TreeMap<K, V>`](TreeMap.md) if you need sorted iteration, unique keys, `floor`/`ceiling` queries, or $O(\log n)$ removal of arbitrary elements.
- Use [`Queue<T>`](Queue.md) for strict FIFO ordering.

> [!NOTE]
> `PriorityQueue<T>` implements `IReadOnlyCollection<T>`, **not** `ICollection<T>` (it uses `enqueue`/`push` and `dequeue`/`pop` rather than `add`/`remove`). It does not provide `remove(item)`, `decrease_key`, or bulk heapify construction, and ties are **not** guaranteed to dequeue in FIFO order (unstable).

---

## Class `PriorityQueueIterator<T>`

```solix
public class PriorityQueueIterator<T> implements IIterator<T>
```

Forward iterator that walks the backing `List<T>` of heap elements from index `0` to `size() - 1`.

### Constructors

#### `PriorityQueueIterator(List<T> heap)`
```solix
public PriorityQueueIterator(List<T> heap)
```
Creates an iterator starting at index `0` of the internal heap list.

### Public Methods

#### `has_next()`
```solix
public bool has_next()
```
Returns `iteration_index < heap_items.size()`.

#### `next()`
```solix
public T next()
```
Returns the next element in **heap-array order** and advances the index.
- **Throws:** `NoSuchElementException("Iterator exhausted")` if exhausted.

> [!WARNING]
> Iteration (`iterator()`, `for_each`, `to_array`, `to_string`) yields elements in **internal binary heap layout order**, **not** sorted priority order. To consume elements in priority order, repeatedly call `dequeue()` until `is_empty()`.

---

## Class `PriorityQueue<T>`

```solix
public class PriorityQueue<T> implements IReadOnlyCollection<T>, IIterable<T>, IStringable
```

### Constructors

#### `PriorityQueue()`
```solix
public PriorityQueue()
```
Creates an empty min-heap using `Collections::compare_values<T>` for ordering.

> [!NOTE]
> With the default comparator, `null` is explicitly treated as the **lowest priority** (never ahead of any non-null element, so `null` dequeues last). This differs from `Collections::compare_values<T>` itself, which orders `null` before non-null values.

#### `PriorityQueue(int32(*)(T, T) comparator)`
```solix
public PriorityQueue(int32(*)(T, T) comparator)
```
Creates an empty heap ordered by `comparator`. Return a value `< 0` when the first argument has **higher priority** (should dequeue before) the second argument. Passing `null` falls back to the default natural comparator.

> [!WARNING]
> When a custom comparator is provided, `null` values are passed straight into it without special-case guarding. Ensure your comparator handles `null` if you enqueue nullable elements.

### Public Methods

#### `enqueue(T item)` / `push(T item)`
```solix
public void enqueue(T item)
public void push(T item)
```
Appends `item` to the end of the heap array and sifts it upward until the heap property is restored. `push` is an alias for `enqueue`.

#### `dequeue()` / `pop()`
```solix
public T dequeue()
public T pop()
```
Removes and returns the highest-priority (root) element, moves the last element to index `0`, and sifts it downward. `pop` is an alias for `dequeue`.
- **Throws:** `InvalidOperationException("PriorityQueue is empty")` if empty.

#### `peek()`
```solix
public T peek()
```
Returns the highest-priority (root) element without removing it.
- **Throws:** `InvalidOperationException("PriorityQueue is empty")` if empty.

> [!WARNING]
> Unlike `Queue`, `Stack`, `Deque`, and `CircularBuffer` (which throw `NoSuchElementException`), `PriorityQueue.dequeue()`, `pop()`, and `peek()` throw **`InvalidOperationException`** when empty.

#### `size()`
```solix
public int32 size()
```
Returns the number of elements in the heap.

#### `is_empty()`
```solix
public bool is_empty()
```
Returns `true` if `size() == 0`.

#### `clear()`
```solix
public void clear()
```
Clears all elements from the backing `List<T>` without shrinking its capacity.

#### `to_array()`
```solix
public T[] to_array()
```
Returns a new array snapshot in **heap-array order** (not sorted).

#### `contains(T item)`
```solix
public bool contains(T item)
```
Scans the backing `List<T>` linearly using `Collections::are_equal<T>` and returns `true` if found.

#### `for_each(void(*)(T) action_callback)`
```solix
public void for_each(void(*)(T) action_callback)
```
Invokes `action_callback` on each element in **heap-array order**. Silently returns if `action_callback == null`.

#### `iterator()`
```solix
public IIterator<T> iterator()
```
Returns a `PriorityQueueIterator<T>` traversing the live backing `List<T>` in heap-array order.

#### `to_string()`
```solix
public String to_string()
```
Formats the backing heap list via `Collections::to_string<T>` (heap-array order).

## Example

```solix
import solix.collections.PriorityQueue;

// Max-heap by reversing comparator order
int32 max_cmp(int32 a, int32 b) { return b - a; }

PriorityQueue<int32> pq = new PriorityQueue<int32>(max_cmp);
pq.enqueue(10);
pq.enqueue(50);
pq.enqueue(25);

int32 highest = pq.dequeue(); // 50
int32 next = pq.peek();       // 25
```
