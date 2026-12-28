# `LinkedList`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/LinkedList.slx`

## Overview

`LinkedList<T>` is a doubly linked list implementing both `IList<T>` and `IDeque<T>`. Each node holds a strong forward pointer (`next_node`) and a **`weak` back-pointer** (`previous_node`) to avoid reference-counting cycles. Its destructor (`~LinkedList()`) calls `clear()`, which iteratively unlinks every node so destroying long lists cannot overflow the call stack.

### Complexity

| Operation | Time | Space | Notes |
| :--- | :--- | :--- | :--- |
| `size`, `is_empty` | $O(1)$ | $O(1)$ | Cached `element_count` |
| `add_first`, `add_last`, `push_front`, `push_back`, `add` | $O(1)$ | $O(1)$ | Allocates one `LinkedListNode<T>` |
| `remove_first`, `remove_last`, `pop_front`, `pop_back`, `peek_first`, `peek_last` | $O(1)$ | $O(1)$ | Unlinks head or tail node |
| `get`, `set` | $O(n)$ | $O(1)$ | Traverses from nearest end (at most $n/2$ hops) |
| `insert(index, item)`, `remove_at(index)` | $O(n)$ | $O(1)$ | $O(1)$ at index `0` or end |
| `index_of`, `contains`, `remove(item)` | $O(n)$ | $O(1)$ | `remove` calls `index_of` then `remove_at` (up to $1.5n$ steps) |
| `reverse` | $O(n)$ | $O(1)$ | In-place pointer reversal |
| `clear`, `to_array`, `filter`, `map`, `for_each` | $O(n)$ | $O(1)$ / $O(n)$ | Iterative traversal |

**When to choose `LinkedList<T>` over siblings:**
- Prefer [`Deque<T>`](Deque.md) for most double-ended queue workloads—its contiguous circular buffer avoids per-node heap allocations and provides $O(1)$ random access.
- Prefer [`List<T>`](List.md) when indexing, sorting, or cache locality matters.
- Use `LinkedList<T>` when you need strictly non-reallocating $O(1)$ push/pop at both ends without resize spikes or direct access to `LinkedListNode<T>` links.

---

## Class `LinkedListNode<T>`

```solix
public class LinkedListNode<T>
```

### Public Fields

| Field | Type | Description |
| :--- | :--- | :--- |
| `value` | `T` | Element stored in this node. |
| `previous_node` | `weak LinkedListNode<T>` | Weak reference to the predecessor node (`null` at the head). |
| `next_node` | `LinkedListNode<T>` | Strong reference to the successor node (`null` at the tail). |

### Constructors

#### `LinkedListNode(T initial_value)`
```solix
public LinkedListNode(T initial_value)
```
Creates an unlinked node storing `initial_value` with both neighbor pointers set to `null`.

---

## Class `LinkedListIterator<T>`

```solix
public class LinkedListIterator<T> implements IIterator<T>
```

Forward iterator that walks `next_node` pointers starting from a given head node.

### Constructors

#### `LinkedListIterator(LinkedListNode<T> head_node)`
```solix
public LinkedListIterator(LinkedListNode<T> head_node)
```
Initializes the iterator at `head_node` (pass `null` for an empty iterator).

### Public Methods

#### `has_next()`
```solix
public bool has_next()
```
Returns `true` if the current node reference is non-null.

#### `next()`
```solix
public T next()
```
Returns the current node's `value` and advances to `current_node.next_node`.
- **Throws:** `NoSuchElementException("Iterator exhausted")` if the iterator has reached the end.

> [!WARNING]
> Because `LinkedListIterator<T>` follows live `next_node` pointers, removing or clearing nodes from the list while iterating will prematurely terminate or detach the iteration.

---

## Class `LinkedList<T>`

```solix
public class LinkedList<T> implements IList<T>, IDeque<T>, ICollection<T>, IIterable<T>, IStringable
```

### Public Fields

| Field | Type | Description |
| :--- | :--- | :--- |
| `head_node` | `LinkedListNode<T>` | First node in the list, or `null` when empty. |
| `tail_node` | `LinkedListNode<T>` | Last node in the list, or `null` when empty. |
| `element_count` | `int32` | Number of nodes currently in the list. |

> [!WARNING]
> Modifying `head_node`, `tail_node`, or `element_count` directly without keeping all links and counts consistent will corrupt list invariants and can trigger null dereferences.

### Constructors & Destructor

#### `LinkedList()`
```solix
public LinkedList()
```
Creates an empty linked list.

#### `LinkedList(T[] initial_items)`
```solix
public LinkedList(T[] initial_items)
```
Creates a linked list populated in order with all elements from `initial_items`. Treats `initial_items == null` as empty.

#### `~LinkedList()`
```solix
~LinkedList()
```
Calls `clear()` to iteratively break all `next_node` / `previous_node` links upon destruction.

### Size & Lifecycle Methods

#### `size()`
```solix
public int32 size()
```
Returns `element_count`.

#### `is_empty()`
```solix
public bool is_empty()
```
Returns `element_count == 0`.

#### `clear()`
```solix
public void clear()
```
Iteratively traverses from `head_node`, nulling both `next_node` and `previous_node` on every node, then resets `head_node = null`, `tail_node = null`, and `element_count = 0`.

### Double-Ended Operations

#### `add_first(T item)` / `push_front(T item)`
```solix
public void add_first(T item)
public void push_front(T item)
```
Prepends a new node containing `item` at the head in $O(1)$ time. `push_front` is an alias for `add_first`.

#### `add_last(T item)` / `push_back(T item)` / `add(T item)`
```solix
public void add_last(T item)
public void push_back(T item)
public void add(T item)
```
Appends a new node containing `item` at the tail in $O(1)$ time. `push_back` and `add` are aliases for `add_last`.

#### `remove_first()` / `pop_front()`
```solix
public T remove_first()
public T pop_front()
```
Unlinks and returns the value of the head node in $O(1)$ time.
- **Throws:** `NoSuchElementException("LinkedList is empty")` if empty.

#### `remove_last()` / `pop_back()`
```solix
public T remove_last()
public T pop_back()
```
Unlinks and returns the value of the tail node in $O(1)$ time.
- **Throws:** `NoSuchElementException("LinkedList is empty")` if empty.

#### `peek_first()`
```solix
public T peek_first()
```
Returns the head node's value without removing it.
- **Throws:** `NoSuchElementException("LinkedList is empty")` if empty.

#### `peek_last()`
```solix
public T peek_last()
```
Returns the tail node's value without removing it.
- **Throws:** `NoSuchElementException("LinkedList is empty")` if empty.

### Indexed & Search Operations

#### `get(int32 index)`
```solix
public T get(int32 index)
```
Returns the element at `index`. Traverses forward from `head_node` if `index < element_count / 2`, or backward from `tail_node` otherwise.
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index >= element_count`.

#### `set(int32 index, T item)`
```solix
public T set(int32 index, T item)
```
Replaces the value at `index` with `item` and returns the previous value.
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index >= element_count`.

#### `insert(int32 index, T item)`
```solix
public void insert(int32 index, T item)
```
Inserts `item` at `index` ($O(1)$ at `0` or `element_count`; $O(n)$ in the middle).
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index > element_count`.

#### `remove_at(int32 index)`
```solix
public T remove_at(int32 index)
```
Removes and returns the element at `index` ($O(1)$ at `0` or `element_count - 1`; $O(n)$ in the middle).
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index >= element_count`.

#### `remove(T item)`
```solix
public bool remove(T item)
```
Finds the first occurrence of `item` via `index_of(item)` and removes it via `remove_at`. Returns `true` if removed, `false` otherwise.

> [!NOTE]
> `remove(item)` performs two traversals (first `index_of`, then `remove_at` from the nearer end) rather than unlinking directly during the scan.

#### `index_of(T item)`
```solix
public int32 index_of(T item)
```
Scans forward from `head_node` using `Collections::are_equal<T>` and returns the index of the first match, or `-1` if absent.

#### `contains(T item)`
```solix
public bool contains(T item)
```
Returns `index_of(item) != -1`.

### Transformation, Conversion & Iteration

#### `to_array()`
```solix
public T[] to_array()
```
Returns a new array of length `element_count` containing all elements from head to tail.

#### `reverse()`
```solix
public void reverse()
```
Reverses the list in place by swapping `previous_node` and `next_node` pointers on every node and updating `head_node` / `tail_node`.

#### `filter(bool(*)(T) predicate)`
```solix
public LinkedList<T> filter(bool(*)(T) predicate)
```
Returns a new `LinkedList<T>` containing all elements for which `predicate` returns `true`, preserving order.
- **Throws:** `ArgumentNullException` if `predicate == null`.

#### `map<U>(U(*)(T) transform)`
```solix
public LinkedList<U> map<U>(U(*)(T) transform)
```
Returns a new `LinkedList<U>` containing `transform(value)` for each element from head to tail.
- **Throws:** `ArgumentNullException` if `transform == null`.

#### `for_each(void(*)(T) action)`
```solix
public void for_each(void(*)(T) action)
```
Invokes `action` on each element from head to tail. No-op if `action == null`.

#### `iterator()`
```solix
public IIterator<T> iterator()
```
Returns a new `LinkedListIterator<T>` positioned at `head_node`.

#### `to_string()`
```solix
public String to_string()
```
Returns a formatted string via `Collections::to_string<T>(this)`.

## Example

```solix
import solix.collections.LinkedList;

LinkedList<int32> list = new LinkedList<int32>();
list.add_last(2);
list.add_first(1);
list.add_last(3);
list.reverse();                 // [3, 2, 1]
int32 front = list.pop_front(); // 3
int32 back = list.pop_back();   // 1
```
