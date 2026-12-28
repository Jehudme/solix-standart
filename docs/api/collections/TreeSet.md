# `TreeSet`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/TreeSet.slx`

## Overview

`TreeSet<T>` is a sorted set of unique elements implementing `ISet<T>`, backed by a self-balancing AVL [`TreeMap<T, bool>`](TreeMap.md). Elements stay strictly ordered at all times (either by natural ordering or a custom comparator), giving guaranteed worst-case $O(\log n)$ membership, insertion, deletion, and min/max access.

### Complexity

| Operation | Time (Worst Case) | Space | Notes |
| :--- | :--- | :--- | :--- |
| `size`, `is_empty` | $O(1)$ | $O(1)$ | Delegates to `TreeMap` |
| `contains`, `first`, `last` | $O(\log n)$ | $O(1)$ | Strict AVL balance |
| `add`, `remove` | $O(\log n)$ | $O(1)$ | Performs 2 tree lookups (`contains_key` + `put`/`remove`) |
| `subset(from, to)` | $O(n \log n)$ | $O(n)$ | Full key scan + insertions into a new `TreeSet<T>` |
| `clear` | $O(n)$ | $O(\log n)$ stack | Unlinks all nodes in backing `TreeMap` |
| `to_array`, `to_list`, `iterator`, `for_each`, `to_string` | $O(n)$ | $O(n)$ | Snapshot `List<T>` in sorted ascending order |
| `union_with`, `difference_with` | $O(m \log(n + m))$ | $O(m)$ | $m$ = size of `other_set` |
| `intersect_with` | $O(n \log(n + m))$ | $O(n)$ | Snapshots `this`, checks `other_set.contains` |
| `is_subset_of`, `is_superset_of` | $O(n \log m)$ / $O(m \log n)$ | $O(n)$ / $O(m)$ | Fast-fails on size mismatch |

**When to choose `TreeSet<T>` over siblings:**
- Use `TreeSet<T>` when you need unique elements kept sorted, deterministic ordered iteration, worst-case $O(\log n)$ bounds, or `first()`/`last()`/`subset()`.
- Use [`HashSet<T>`](HashSet.md) when you only need fast average-case $O(1)$ membership and order does not matter.
- Use [`BitSet`](BitSet.md) for dense sets of non-negative integers.

> [!NOTE]
> `TreeSet<T>` implements `ISet<T>` (not `ICollection<T>`). Its comparator ordering rules and `null`-element behavior match [`TreeMap<K, V>`](TreeMap.md): with the default comparator (`Collections::compare_values<T>`), `null` is allowed and sorts first.

---

## Class `TreeSetIterator<T>`

```solix
public class TreeSetIterator<T> implements IIterator<T>
```

Forward iterator over a **snapshot `List<T>`** of set elements in ascending sorted order.

### Constructors

#### `TreeSetIterator(List<T> keys)`
```solix
public TreeSetIterator(List<T> keys)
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
Returns the next element in sorted order and advances the cursor.
- **Throws:** `NoSuchElementException("Iterator exhausted")` if exhausted.

> [!TIP]
> Because `TreeSet.iterator()` snapshots `internal_map.keys()` eagerly, mutating the set while iterating will not corrupt traversal (new changes are not visible to the already-created iterator).

---

## Class `TreeSet<T>`

```solix
public class TreeSet<T> implements ISet<T>, IReadOnlyCollection<T>, IIterable<T>, IStringable
```

### Constructors & Destructor

| Constructor | Behavior |
| :--- | :--- |
| `public TreeSet()` | Empty set ordered by `Collections::compare_values<T>`. |
| `public TreeSet(int32(*)(T, T) comparator)` | Empty set ordered by `comparator` (preserved by `subset`). |
| `public TreeSet(T[] items)` | Inserts all elements from `items` (null-safe; uses default ordering). |
| `public TreeSet(ICollection<T> other_collection)` | Inserts all elements from `other_collection.iterator()` (null-safe; uses default ordering). |

#### `~TreeSet()`
```solix
~TreeSet()
```
Calls `clear()` to unlink all nodes in the backing `TreeMap`.

> [!NOTE]
> The collection constructor accepts `ICollection<T>`, not `ISet<T>`. To construct a `TreeSet<T>` from another set, pass `other.to_array()` or `other.to_list()`.

### Membership, Order & Range Methods

#### `size()`
```solix
public int32 size()
```
Returns the number of elements in the set.

#### `is_empty()`
```solix
public bool is_empty()
```
Returns `size() == 0`.

#### `clear()`
```solix
public void clear()
```
Removes all elements from the backing `TreeMap`.

#### `contains(T item)`
```solix
public bool contains(T item)
```
Returns `true` if an element comparing equal (`0`) to `item` is present.

#### `add(T item)`
```solix
public bool add(T item)
```
Inserts `item` if no equivalent element exists. Returns `true` if added, or `false` if already present.

#### `remove(T item)`
```solix
public bool remove(T item)
```
Removes the element comparing equal to `item` if present. Returns `true` if removed, or `false` otherwise.

#### `first()`
```solix
public T first()
```
Returns the smallest element in the set.
- **Throws:** `NoSuchElementException("TreeSet is empty")` if empty.

#### `last()`
```solix
public T last()
```
Returns the largest element in the set.
- **Throws:** `NoSuchElementException("TreeSet is empty")` if empty.

#### `subset(T from_element, T to_element)`
```solix
public TreeSet<T> subset(T from_element, T to_element)
```
Returns a **new independent `TreeSet<T>`** (preserving this set's custom comparator) containing all elements `x` in the **half-open interval `[from_element, to_element)`** (i.e., `compare(x, from_element) >= 0 && compare(x, to_element) < 0`). Returns an empty set if `from_element >= to_element`.

> [!WARNING]
> `subset` is implemented by materializing **all** keys via `internal_map.keys()`, scanning them linearly, and inserting matches into a new `TreeSet<T>` ($O(n \log n)$ worst case), rather than performing a pruned $O(\log n + k)$ range walk.

### Conversion & Traversal Methods

#### `to_array()`
```solix
public T[] to_array()
```
Returns a new array containing all elements in ascending sorted order.

#### `to_list()`
```solix
public List<T> to_list()
```
Returns a new snapshot `List<T>` in ascending sorted order.

#### `iterator()`
```solix
public IIterator<T> iterator()
```
Returns a `TreeSetIterator<T>` over a sorted snapshot `List<T>`.

#### `for_each(void(*)(T) action_callback)`
```solix
public void for_each(void(*)(T) action_callback)
```
Snapshots keys and invokes `action_callback` on each element in ascending sorted order. No-op if `action_callback == null`.

### Set Algebra Methods

Each method provides overloads for both `TreeSet<T>` and `ISet<T>`.

#### `union_with(TreeSet<T> other_set)` / `union_with(ISet<T> other_set)`
```solix
public void union_with(TreeSet<T> other_set)
public void union_with(ISet<T> other_set)
```
Adds all elements from `other_set` into `this` in place. No-op if `other_set == null`.

#### `intersect_with(TreeSet<T> other_set)` / `intersect_with(ISet<T> other_set)`
```solix
public void intersect_with(TreeSet<T> other_set)
public void intersect_with(ISet<T> other_set)
```
Retains only elements also contained in `other_set`.

> [!WARNING]
> Passing `other_set == null` **clears `this` set**.

#### `difference_with(TreeSet<T> other_set)` / `difference_with(ISet<T> other_set)`
```solix
public void difference_with(TreeSet<T> other_set)
public void difference_with(ISet<T> other_set)
```
Removes all elements of `other_set` from `this` in place. No-op if `other_set == null`.

#### `is_subset_of(TreeSet<T> other_set)` / `is_subset_of(ISet<T> other_set)`
```solix
public bool is_subset_of(TreeSet<T> other_set)
public bool is_subset_of(ISet<T> other_set)
```
Returns `true` if every element of `this` is contained in `other_set`. Returns `false` if `other_set == null` or `this.size() > other_set.size()`.

#### `is_superset_of(TreeSet<T> other_set)` / `is_superset_of(ISet<T> other_set)`
```solix
public bool is_superset_of(TreeSet<T> other_set)
public bool is_superset_of(ISet<T> other_set)
```
Returns `true` if every element of `other_set` is contained in `this`. Returns `true` if `other_set == null`, and `false` if `other_set.size() > this.size()`.

#### `to_string()`
```solix
public String to_string()
```
Formats elements as `"[e1, e2, ...]"` in ascending sorted order via `Collections::to_string<T>(this.to_list())`.

## Example

```solix
import solix.collections.TreeSet;

TreeSet<int32> ids = new TreeSet<int32>();
ids.add(40);
ids.add(10);
ids.add(30);
ids.add(20);

int32 min_id = ids.first();                // 10
int32 max_id = ids.last();                 // 40
TreeSet<int32> mid = ids.subset(15, 35);   // [20, 30]
```
