# `List`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/List.slx`

## Overview

`List<T>` is a dynamically resizable, contiguous array-backed sequence implementing `IList<T>`. It is the default general-purpose sequence container in Solix when you need fast $O(1)$ random access, cache-friendly iteration, operator indexing (`list[i]`), or functional transforms (`filter`, `map`, `reduce`, `find`, `any`, `all`).

### Complexity

| Operation | Time | Space | Notes |
| :--- | :--- | :--- | :--- |
| `get`, `set`, `operator[]`, `size`, `capacity`, `is_empty` | $O(1)$ | $O(1)$ | Direct array indexing |
| `add` | $O(1)$ amortized / $O(n)$ worst | $O(1)$ amortized | Doubles capacity up to `1073741824` ($2^{30}$) |
| `insert(index, item)`, `remove_at(index)` | $O(n)$ | $O(1)$ | $O(1)$ (amortized for `insert`) when operating at the end |
| `remove(item)`, `index_of(item)`, `contains(item)` | $O(n)$ | $O(1)$ | Linear scan via `Collections::are_equal<T>` |
| `clear` | $O(n)$ | $O(1)$ | Clears slots to `default(T)`; retains capacity |
| `ensure_capacity`, `shrink_to_fit` | $O(n)$ when reallocating | $O(n)$ temporary | Copies into a newly allocated array |
| `reverse` | $O(n)$ | $O(1)$ | In-place two-pointer swap |
| `sub_list`, `to_array`, `filter`, `map` | $O(n)$ | $O(n)$ | Returns a new independent copy |
| `reduce`, `any`, `all`, `count_if`, `find`, `for_each` | $O(n)$ | $O(1)$ | Short-circuits for `any`, `all`, `find` |
| `sort` | $O(n \log n)$ avg / $O(n^2)$ worst | $O(\log n)$ avg | Delegates to `Algorithms::sort<T>` (unstable QuickSort) |

**When to choose `List<T>` over siblings:**
- Prefer `List<T>` over [`LinkedList<T>`](LinkedList.md) for almost all sequential workloads, random indexing, and appending at the back.
- Prefer [`Deque<T>`](Deque.md) if you frequently insert or remove at index `0` (front).
- Prefer [`CircularBuffer<T>`](CircularBuffer.md) when you need a bounded rolling window that never reallocates.

---

## Class `ListIterator<T>`

```solix
public class ListIterator<T> implements IIterator<T>
```

Forward iterator over the backing array snapshot of a `List<T>`.

### Constructors

#### `ListIterator(T[] data_array, int32 element_count)`
```solix
public ListIterator(T[] data_array, int32 element_count)
```
Creates an iterator that walks `data_array` from index `0` up to (excluding) `element_count`.

> [!WARNING]
> `ListIterator<T>` captures a reference to the backing array and a snapshot of `count` at creation time. Reallocations (`ensure_capacity`, `shrink_to_fit`, or growing `add`) switch the list to a new array while the iterator continues reading the old array; in-place mutations (`set`, `insert`, `remove_at`, `clear`) modify the shared array while keeping the old `element_count` bound.

### Public Methods

#### `has_next()`
```solix
public bool has_next()
```
Returns `true` while the internal cursor is less than `element_count`.

#### `next()`
```solix
public T next()
```
Returns the element at the current cursor and advances the cursor by `1`.
- **Throws:** `NoSuchElementException("Iterator exhausted")` if called when `!has_next()`.

---

## Class `List<T>`

```solix
public class List<T> implements IList<T>, ICollection<T>, IIterable<T>, IStringable
```

### Public Fields

| Field | Type | Description |
| :--- | :--- | :--- |
| `data` | `T[]` | Backing contiguous storage array (length equals `capacity()`). |
| `count` | `int32` | Number of active elements stored in `data[0..count-1]`. |

> [!WARNING]
> Both `data` and `count` are exposed publicly. Modifying them directly can violate invariants (such as `0 <= count <= data.length`) or leave unreferenced elements dangling.

### Constructors

#### `List()`
```solix
public List()
```
Creates an empty list with default initial capacity `16`.

#### `List(int32 initial_capacity)`
```solix
public List(int32 initial_capacity)
```
Creates an empty list with backing capacity `max(4, initial_capacity)`.
- **Throws:** `IllegalArgumentException` if `initial_capacity < 0`.

#### `List(T[] initial_items)`
```solix
public List(T[] initial_items)
```
Copies all elements from `initial_items` into a new backing array of capacity `max(4, initial_items.length)`.
- **Null handling:** If `initial_items == null`, initializes an empty list with capacity `16`.

#### `List(ICollection<T> other_collection)`
```solix
public List(ICollection<T> other_collection)
```
Allocates capacity `max(4, other_collection.size())` and copies all elements returned by `other_collection.iterator()`.
- **Null handling:** If `other_collection == null`, initializes an empty list with capacity `16`.

> [!NOTE]
> Because `ISet<T>` does not extend `ICollection<T>`, pass `set.to_list()` or `set.to_array()` when constructing a `List<T>` from a `HashSet<T>` or `TreeSet<T>`.

### Static Factory Methods

#### `of<T, args...>(args... items)`
```solix
public static List<T> of<T, args...>(args... items)
```
Constructs a `List<T>` populated with the variadic arguments in order. Internally packs `items` into a tuple, pre-allocates capacity `max(4, length)`, and adds each item cast to `(T)`.

### Capacity & Lifecycle Methods

#### `size()`
```solix
public int32 size()
```
Returns the number of elements currently in the list (`this.count`).

#### `capacity()`
```solix
public int32 capacity()
```
Returns the current length of the backing array (`this.data.length`).

#### `is_empty()`
```solix
public bool is_empty()
```
Returns `true` if `count == 0`, otherwise `false`.

#### `clear()`
```solix
public void clear()
```
Assigns `default(T)` to every active slot `data[0..count-1]` (allowing reference-counted/managed objects to be released) and resets `count` to `0`. Does **not** shrink the backing array; call `shrink_to_fit()` afterwards if you need to reclaim memory.

#### `to_array()`
```solix
public T[] to_array()
```
Allocates and returns a new array of exact length `count` containing a shallow copy of the active elements.

#### `ensure_capacity(int32 minimum_capacity)`
```solix
public void ensure_capacity(int32 minimum_capacity)
```
Guarantees that `capacity() >= minimum_capacity`. When growth is required, capacity doubles (`data.length * 2`), is clamped upward to `minimum_capacity`, and is capped at `1073741824` ($2^{30}$).
- **Throws:** `OutOfMemoryException` if `minimum_capacity < 0`, `minimum_capacity > 1073741824`, or if capacity overflows.

#### `shrink_to_fit()`
```solix
public void shrink_to_fit()
```
If `capacity() > size()`, reallocates the backing array to `max(4, count)` and copies active elements into it.

### Positional & Mutation Methods

#### `get(int32 index)` / `operator[](int32 index)`
```solix
public T get(int32 index)
public T operator[](int32 index)
```
Returns the element at zero-based position `index`.
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index >= count`.

#### `set(int32 index, T item)` / `operator[](int32 index, T item)`
```solix
public T set(int32 index, T item)
public void operator[](int32 index, T item)
```
Replaces the element at `index` with `item`. `set` returns the previous element; the index-assignment operator returns `void`.
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index >= count`.

#### `add(T item)`
```solix
public void add(T item)
```
Appends `item` to the end of the list, doubling capacity first if `count == data.length`.
- **Throws:** `OutOfMemoryException` if maximum capacity (`1073741824`) is exceeded.

#### `insert(int32 index, T item)`
```solix
public void insert(int32 index, T item)
```
Inserts `item` at `index`, shifting existing elements in `[index, count - 1]` right by one slot. Allows `index == count` to append.
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index > count`; `OutOfMemoryException` on capacity overflow.

#### `remove_at(int32 index)`
```solix
public T remove_at(int32 index)
```
Removes and returns the element at `index`, shifting elements in `[index + 1, count - 1]` left by one slot and writing `default(T)` into the vacated tail slot.
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index >= count`.

#### `remove(T item)`
```solix
public bool remove(T item)
```
Finds the first element matching `item` via `index_of(item)` and removes it if found. Returns `true` if removed, or `false` if not present.

#### `index_of(T item)`
```solix
public int32 index_of(T item)
```
Scans from index `0` to `count - 1` using `Collections::are_equal<T>` and returns the index of the first match, or `-1` if none is found.

#### `contains(T item)`
```solix
public bool contains(T item)
```
Returns `index_of(item) != -1`.

#### `sub_list(int32 start_index, int32 count_to_take)`
```solix
public List<T> sub_list(int32 start_index, int32 count_to_take)
```
Returns a **new independent** `List<T>` containing `count_to_take` elements copied from `start_index`. Mutating the returned list does not affect the original.
- **Throws:** `IndexOutOfBoundsException` if `start_index < 0`, `count_to_take < 0`, `start_index > count`, or `count_to_take > count - start_index`.

#### `reverse()`
```solix
public void reverse()
```
Reverses the elements of this list in place.

#### `sort(int32(*)(T, T) comparator)`
```solix
public void sort(int32(*)(T, T) comparator)
```
Sorts this list in place by delegating to [`Algorithms::sort<T>`](Algorithms.md#sorttlistt-list-int32t-t-comparator) (unstable Lomuto QuickSort).
- **Throws:** `ArgumentNullException` if `comparator == null`.

### Functional & Iteration Methods

#### `for_each(void(*)(T) action)`
```solix
public void for_each(void(*)(T) action)
```
Invokes `action` on each element from index `0` to `count - 1`. Silently returns without throwing if `action == null`.

#### `filter(bool(*)(T) predicate)`
```solix
public List<T> filter(bool(*)(T) predicate)
```
Returns a new `List<T>` containing all elements for which `predicate(elem)` returns `true`, preserving order.
- **Throws:** `ArgumentNullException` if `predicate == null`.

#### `map<U>(U(*)(T) transform)`
```solix
public List<U> map<U>(U(*)(T) transform)
```
Returns a new `List<U>` pre-sized to `count` containing `transform(elem)` for each element in order.
- **Throws:** `ArgumentNullException` if `transform == null`.

#### `reduce(T initial_value, T(*)(T, T) accumulator)`
```solix
public T reduce(T initial_value, T(*)(T, T) accumulator)
```
Left-folds the list starting from `initial_value`, repeatedly updating `acc = accumulator(acc, elem)`. Returns `initial_value` when the list is empty.
- **Throws:** `ArgumentNullException` if `accumulator == null`.

#### `reduce(T(*)(T, T) accumulator)`
```solix
public T reduce(T(*)(T, T) accumulator)
```
Left-folds the list starting from element `0`, iterating from index `1` to `count - 1`. Returns element `0` directly for a single-element list.
- **Throws:** `ArgumentNullException` if `accumulator == null`; `NoSuchElementException("Cannot reduce an empty list")` if `count == 0`.

#### `any(bool(*)(T) predicate)`
```solix
public bool any(bool(*)(T) predicate)
```
Returns `true` if `predicate` returns `true` for at least one element (short-circuits on first match); returns `false` on an empty list.
- **Throws:** `ArgumentNullException` if `predicate == null`.

#### `all(bool(*)(T) predicate)`
```solix
public bool all(bool(*)(T) predicate)
```
Returns `true` if `predicate` returns `true` for every element (short-circuits on first `false`); returns `true` vacuously on an empty list.
- **Throws:** `ArgumentNullException` if `predicate == null`.

#### `count_if(bool(*)(T) predicate)`
```solix
public int32 count_if(bool(*)(T) predicate)
```
Returns the number of elements for which `predicate` returns `true`.
- **Throws:** `ArgumentNullException` if `predicate == null`.

#### `find(bool(*)(T) predicate)`
```solix
public Optional<T> find(bool(*)(T) predicate)
```
Returns `new Optional<T>(elem)` for the first element satisfying `predicate`, or an empty `Optional<T>()` if none matches.
- **Throws:** `ArgumentNullException` if `predicate == null`.

#### `iterator()`
```solix
public IIterator<T> iterator()
```
Returns a new `ListIterator<T>` over the current backing array and element count.

#### `to_string()`
```solix
public String to_string()
```
Returns a formatted string via `Collections::to_string<T>(this)` (e.g., `"[1, 2, 3]"`).

## Example

```solix
import solix.collections.List;
import solix.core.Optional;

bool is_even(int32 x) { return x % 2 == 0; }
int32 double_it(int32 x) { return x * 2; }
int32 sum(int32 a, int32 b) { return a + b; }

List<int32> nums = List::of<int32>(1, 2, 3, 4, 5, 6);
nums[0] = 10; // [10, 2, 3, 4, 5, 6]

List<int32> doubled_evens = nums.filter(is_even).map<int32>(double_it); // [20, 4, 8, 12]
int32 total = doubled_evens.reduce(0, sum);                              // 44
Optional<int32> first_big = nums.find(bool(int32 x) => x > 5);           // Optional(10)
```
