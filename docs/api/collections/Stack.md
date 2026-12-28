# `Stack`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/Stack.slx`

## Overview

`Stack<T>` is a LIFO (last-in, first-out) stack backed by a [`List<T>`](List.md). Pushing and popping operate on the end of the backing array for $O(1)$ amortized performance and strong cache locality.

### Complexity

| Operation | Time | Space | Notes |
| :--- | :--- | :--- | :--- |
| `size`, `is_empty`, `peek`, `pop`, `get` | $O(1)$ | $O(1)$ | `pop` / `peek` operate at `size() - 1` |
| `push`, `add` | $O(1)$ amortized / $O(n)$ worst | $O(1)$ amortized | Doubles capacity via `List<T>` (max `1073741824`) |
| `contains`, `remove` | $O(n)$ | $O(1)$ | Linear scan from **bottom** (`index 0`) |
| `clear` | $O(n)$ | $O(1)$ | Resets active slots to `default(T)`; retains capacity |
| `to_array` | $O(n)$ | $O(n)$ | **Bottom-to-top** order |

> [!WARNING]
> Pay close attention to **element order across methods**:
> - `iterator()` and `to_string()` traverse **top-to-bottom (LIFO)**—the most recently pushed element comes first.
> - `get(index)` and `to_array()` expose the backing `List<T>` order: **bottom-to-top** (`get(0)` is the oldest item, `get(size() - 1)` is the top).
> - `remove(item)` delegates to `List.remove`, so if duplicates exist, it removes the occurrence closest to the **bottom** of the stack.

---

## Class `StackIterator<T>`

```solix
public class StackIterator<T> implements IIterator<T>
```

Forward iterator traversing a `Stack<T>` in LIFO (top-to-bottom) order by reading `stack_reference.get(stack_reference.size() - 1 - current_offset)`.

### Constructors

#### `StackIterator(Stack<T> stack_ref)`
```solix
public StackIterator(Stack<T> stack_ref)
```
Creates an iterator starting at offset `0` (the top of `stack_ref`).

### Public Methods

#### `has_next()`
```solix
public bool has_next()
```
Returns `current_offset < stack_reference.size()`.

#### `next()`
```solix
public T next()
```
Returns the next element from top to bottom and increments `current_offset`.
- **Throws:** `NoSuchElementException("Iterator exhausted")` if `!has_next()`.

> [!WARNING]
> `StackIterator<T>` queries live `stack_reference.size()` and `get(...)` on each call. Pushing or popping during iteration shifts indices and can skip or repeat elements.

---

## Class `Stack<T>`

```solix
public class Stack<T> implements ICollection<T>, IIterable<T>, IStringable
```

### Constructors

#### `Stack()`
```solix
public Stack()
```
Creates an empty stack with default initial capacity `16`.

#### `Stack(int32 initial_capacity)`
```solix
public Stack(int32 initial_capacity)
```
Creates an empty stack with backing capacity `max(4, initial_capacity)`.
- **Throws:** `IllegalArgumentException` if `initial_capacity < 0` (propagated from `List(int32)`).

### Public Methods

#### `size()`
```solix
public int32 size()
```
Returns the number of elements on the stack.

#### `is_empty()`
```solix
public bool is_empty()
```
Returns `true` if the stack has no elements.

#### `clear()`
```solix
public void clear()
```
Removes all elements from the stack and writes `default(T)` to cleared slots without shrinking capacity.

#### `push(T item)` / `add(T item)`
```solix
public void push(T item)
public void add(T item)
```
Pushes `item` onto the top of the stack. `add` is an alias for `push` implementing `ICollection<T>`.
- **Throws:** `OutOfMemoryException` if the backing `List<T>` exceeds maximum capacity (`1073741824`).

#### `pop()`
```solix
public T pop()
```
Removes and returns the top element.
- **Throws:** `NoSuchElementException("Stack is empty")` if empty.

#### `peek()`
```solix
public T peek()
```
Returns the top element without removing it.
- **Throws:** `NoSuchElementException("Stack is empty")` if empty.

#### `get(int32 index)`
```solix
public T get(int32 index)
```
Returns the element at **bottom-to-top** index `index` (`0` = bottom, `size() - 1` = top).
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index >= size()`.

#### `contains(T item)`
```solix
public bool contains(T item)
```
Returns `true` if an element matching `item` (per `Collections::are_equal<T>`) is present.

#### `remove(T item)`
```solix
public bool remove(T item)
```
Removes the first matching element searching from the **bottom** (`index 0`) and returns `true`, or `false` if not found.

#### `to_array()`
```solix
public T[] to_array()
```
Returns a new array containing elements in **bottom-to-top** order (oldest element at index `0`, top at index `size() - 1`).

#### `iterator()`
```solix
public IIterator<T> iterator()
```
Returns a `StackIterator<T>` traversing **top-to-bottom** (LIFO).

#### `to_string()`
```solix
public String to_string()
```
Formats elements in **top-to-bottom** (LIFO) order via `Collections::to_string<T>(this)`.

## Example

```solix
import solix.collections.Stack;

Stack<int32> s = new Stack<int32>();
s.push(10);
s.push(20);
s.push(30);

int32 top = s.peek();      // 30
int32 bottom = s.get(0);   // 10 (bottom-to-top indexing)
// s.to_string() => "[30, 20, 10]" (top-to-bottom iteration)
int32 popped = s.pop();    // 30
```
