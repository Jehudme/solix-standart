# `HashSet`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/HashSet.slx`

## Overview

`HashSet<T>` is an unordered set of unique elements implementing `ISet<T>`, backed internally by a [`HashMap<T, bool>`](HashMap.md). It supports custom hashers, custom equality predicates, `null` elements, snapshot iteration, and standard in-place set algebra (`union_with`, `intersect_with`, `difference_with`).

### Complexity

| Operation | Time (Average) | Time (Worst) | Space | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `size`, `is_empty` | $O(1)$ | $O(1)$ | $O(1)$ | Delegates to `HashMap` |
| `contains` | $O(1)$ | $O(n)$ | $O(1)$ | Single hash lookup |
| `add`, `remove` | $O(1)$ | $O(n)$ | $O(1)$ | Performs 2 hash lookups (`contains_key` + `put`/`remove`) |
| `clear` | $O(\text{capacity})$ | $O(\text{capacity})$ | $O(1)$ | Clears backing map without shrinking |
| `to_array`, `to_list`, `iterator`, `for_each`, `to_string` | $O(\text{capacity} + n)$ | $O(\text{capacity} + n)$ | $O(n)$ | Allocates a snapshot `List<T>` |
| `union_with`, `difference_with` | $O(m)$ avg | $O(n \cdot m)$ | $O(m)$ | $m$ = size of `other_set` |
| `intersect_with` | $O(n)$ avg | $O(n \cdot m)$ | $O(n)$ | Snapshots `this` keys, removes absent items |
| `is_subset_of` | $O(n)$ avg | $O(n \cdot m)$ | $O(n)$ | Fast-fails if `this.size() > other.size()` |
| `is_superset_of` | $O(m)$ avg | $O(n \cdot m)$ | $O(m)$ | Fast-fails if `other.size() > this.size()` |

**When to choose `HashSet<T>` over siblings:**
- Use `HashSet<T>` for fast unordered deduplication and membership checks.
- Use [`TreeSet<T>`](TreeSet.md) when you need sorted elements, `first()`/`last()`, `subset(from, to)`, or worst-case $O(\log n)$ guarantees.
- Use [`BitSet`](BitSet.md) for dense sets of non-negative integers.

> [!NOTE]
> `HashSet<T>` implements `ISet<T>` (not `ICollection<T>`) because `add(T)` returns `bool`. All hashing, `null`-key, and equality caveats from [`HashMap<K, V>`](HashMap.md) apply directly here.

---

## Class `HashSetIterator<T>`

```solix
public class HashSetIterator<T> implements IIterator<T>
```

Forward iterator over a **snapshot `List<T>`** of set elements.

### Constructors

#### `HashSetIterator(List<T> keys)`
```solix
public HashSetIterator(List<T> keys)
```
Creates an iterator starting at index `0` of `keys`.

### Public Methods

#### `has_next()`
```solix
public bool has_next()
```
Returns `iteration_index < key_items.size()`.

#### `next()`
```solix
public T next()
```
Returns the next element from the snapshot list and advances the cursor.
- **Throws:** `NoSuchElementException("Iterator exhausted")` if exhausted.

> [!TIP]
> Because `HashSet.iterator()` snapshots `internal_map.keys()` eagerly, you can safely call `add` or `remove` on the `HashSet` while iterating over it—though changes made after `iterator()` is called will not be reflected in the ongoing traversal.

---

## Class `HashSet<T>`

```solix
public class HashSet<T> implements ISet<T>, IReadOnlyCollection<T>, IIterable<T>, IStringable
```

### Constructors

| Constructor | Behavior |
| :--- | :--- |
| `public HashSet()` | Empty set; default capacity `16`, default hash/equality. |
| `public HashSet(int32 initial_capacity)` | Empty set; capacity `max(4, initial_capacity)`. |
| `public HashSet(int32(*)(T) hasher)` | Empty set; custom hasher, default equality. |
| `public HashSet(int32 initial_capacity, int32(*)(T) hasher)` | Empty set; custom initial capacity and hasher. |
| `public HashSet(int32(*)(T) hasher, bool(*)(T, T) key_equality)` | Empty set; custom hasher and equality callback. |
| `public HashSet(int32 initial_capacity, int32(*)(T) hasher, bool(*)(T, T) key_equality)` | Empty set; custom capacity, hasher, and equality. |
| `public HashSet(T[] items)` | Inserts all elements from `items`. Safe if `items == null` (creates empty set). |
| `public HashSet(ICollection<T> other_collection)` | Inserts all elements from `other_collection.iterator()`. Safe if `null`. |

> [!NOTE]
> The collection constructor accepts `ICollection<T>`, not `ISet<T>`. To copy another `HashSet<T>` or `TreeSet<T>`, pass `other.to_array()` or `other.to_list()`.

### Membership & Conversion Methods

#### `size()`
```solix
public int32 size()
```
Returns the number of unique elements in the set.

#### `is_empty()`
```solix
public bool is_empty()
```
Returns `size() == 0`.

#### `clear()`
```solix
public void clear()
```
Removes all elements without shrinking the backing hash table.

#### `contains(T item)`
```solix
public bool contains(T item)
```
Returns `true` if an equivalent element exists in the set.

#### `add(T item)`
```solix
public bool add(T item)
```
Inserts `item` if not already present. Returns `true` if the set changed, or `false` if an equal element was already stored.
- **Throws:** `OutOfMemoryException` if the underlying `HashMap` exceeds maximum capacity (`1073741824`).

#### `remove(T item)`
```solix
public bool remove(T item)
```
Removes `item` if present. Returns `true` if an element was removed, or `false` otherwise.

#### `to_array()`
```solix
public T[] to_array()
```
Returns a new array containing all elements in unspecified hash bucket order.

#### `to_list()`
```solix
public List<T> to_list()
```
Returns a new snapshot `List<T>` containing all elements in unspecified hash bucket order.

#### `iterator()`
```solix
public IIterator<T> iterator()
```
Returns a `HashSetIterator<T>` over an eager snapshot `List<T>` of the current elements.

#### `for_each(void(*)(T) action_callback)`
```solix
public void for_each(void(*)(T) action_callback)
```
Snapshots the keys and invokes `action_callback` on each element in unspecified order. Silently returns if `action_callback == null`.

### Set Algebra Methods

Each method provides overloads for both `HashSet<T>` and `ISet<T>`.

#### `union_with(HashSet<T> other_set)` / `union_with(ISet<T> other_set)`
```solix
public void union_with(HashSet<T> other_set)
public void union_with(ISet<T> other_set)
```
Adds every element of `other_set` into `this` in place. No-op if `other_set == null`.

#### `intersect_with(HashSet<T> other_set)` / `intersect_with(ISet<T> other_set)`
```solix
public void intersect_with(HashSet<T> other_set)
public void intersect_with(ISet<T> other_set)
```
Retains only elements that are also present in `other_set`.

> [!WARNING]
> If `other_set == null`, `intersect_with` **clears `this` set** (intersection with an empty/null set is empty).

#### `difference_with(HashSet<T> other_set)` / `difference_with(ISet<T> other_set)`
```solix
public void difference_with(HashSet<T> other_set)
public void difference_with(ISet<T> other_set)
```
Removes every element of `other_set` from `this` in place. No-op if `other_set == null`.

#### `is_subset_of(HashSet<T> other_set)` / `is_subset_of(ISet<T> other_set)`
```solix
public bool is_subset_of(HashSet<T> other_set)
public bool is_subset_of(ISet<T> other_set)
```
Returns `true` if every element in `this` is contained in `other_set`. Returns `false` if `other_set == null` or `this.size() > other_set.size()`.

#### `is_superset_of(HashSet<T> other_set)` / `is_superset_of(ISet<T> other_set)`
```solix
public bool is_superset_of(HashSet<T> other_set)
public bool is_superset_of(ISet<T> other_set)
```
Returns `true` if every element in `other_set` is contained in `this`. Returns `true` if `other_set == null` (unlike `is_subset_of`, which returns `false`), and `false` if `other_set.size() > this.size()`.

#### `to_string()`
```solix
public String to_string()
```
Formats elements as `"[e1, e2, ...]"` in unspecified hash bucket order via `Collections::to_string<T>(this.to_list())`.

## Example

```solix
import solix.collections.HashSet;

HashSet<int32> a = new HashSet<int32>();
a.add(1);
a.add(2);
a.add(2); // false (duplicate)

HashSet<int32> b = new HashSet<int32>();
b.add(2);
b.add(3);

a.union_with(b); // {1, 2, 3}
bool has_two = a.contains(2); // true
```
