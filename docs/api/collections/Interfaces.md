# `Interfaces`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/Interfaces.slx`

## Overview

`Interfaces` defines the shared contracts implemented across `solix.collections`. Programming against these interfaces lets functions accept multiple concrete containers interchangeably (for example, accepting `IList<T>` for either `List<T>` or `LinkedList<T>`, or `ISet<T>` for either `HashSet<T>` or `TreeSet<T>`).

### Hierarchy Summary

| Interface | Extends | Implemented By |
| :--- | :--- | :--- |
| `IIterator<T>` | — | `ListIterator`, `LinkedListIterator`, `DequeIterator`, `CircularBufferIterator`, `StackIterator`, `PriorityQueueIterator`, `HashSetIterator`, `TreeSetIterator` |
| `IIterable<T>` | — | All sequential collections, sets, `PriorityQueue` |
| `IReadOnlyCollection<T>` | `IIterable<T>`, `IStringable` | All collections, sets, `PriorityQueue` |
| `ICollection<T>` | `IReadOnlyCollection<T>` | `List`, `LinkedList`, `Deque`, `Queue`, `Stack`, `CircularBuffer` |
| `IList<T>` | `ICollection<T>` | `List`, `LinkedList` |
| `IDeque<T>` | `ICollection<T>` | `Deque`, `LinkedList` |
| `ISet<T>` | `IReadOnlyCollection<T>` | `HashSet`, `TreeSet` |
| `IMap<K, V>` | `IStringable` | `HashMap`, `TreeMap` |

> [!NOTE]
> `ISet<T>` extends `IReadOnlyCollection<T>` rather than `ICollection<T>` because its `add(T)` method returns `bool` (whether the element was newly inserted) instead of `void`. Consequently, constructors like `List(ICollection<T>)`, `HashSet(ICollection<T>)`, and `TreeSet(ICollection<T>)` do not accept an `ISet<T>` directly.

> [!NOTE]
> `IMap<K, V>` does not extend `IIterable<T>` or `IReadOnlyCollection<T>`. To iterate a map, retrieve a snapshot list via `keys()`, `values()`, or `entries()`, or call the concrete class's `for_each` method.

---

## Interface `IIterator<T>`

```solix
public interface IIterator<T>
```

Cursor-style forward iterator over elements of type `T`.

### Methods

#### `has_next()`
```solix
bool has_next()
```
Returns `true` if at least one more element remains to be returned by `next()`, or `false` if the iterator is exhausted. Calling `has_next()` does not advance the cursor.

#### `next()`
```solix
T next()
```
Returns the next element of type `T` and advances the iterator cursor by one position.
- **Throws:** `NoSuchElementException` when called after `has_next()` returns `false` (by convention across all standard implementations).

> [!WARNING]
> Standard iterators do not implement fail-fast concurrent modification checks. Mutating a `List`, `LinkedList`, `Deque`, `Queue`, `Stack`, `CircularBuffer`, or `PriorityQueue` during iteration can skip, duplicate, or expose stale elements. By contrast, `HashSet` and `TreeSet` iterators traverse an eager snapshot list created by `iterator()`.

---

## Interface `IIterable<T>`

```solix
public interface IIterable<T>
```

Marks a type as capable of producing a forward `IIterator<T>`.

### Methods

#### `iterator()`
```solix
IIterator<T> iterator()
```
Returns a new `IIterator<T>` positioned before the first element. Iteration order depends on the concrete container (insertion order for lists/queues/deques, LIFO for `Stack`, oldest-to-newest for `CircularBuffer`, heap-array order for `PriorityQueue`, sorted order for `TreeSet`, and unspecified bucket order for `HashSet`).

---

## Interface `IReadOnlyCollection<T>`

```solix
public interface IReadOnlyCollection<T> extends IIterable<T>, IStringable
```

Read-only view of an iterable collection with a known size, membership test, and string representation.

### Methods

#### `size()`
```solix
int32 size()
```
Returns the number of elements currently stored in the collection.

#### `is_empty()`
```solix
bool is_empty()
```
Returns `true` if `size() == 0`, otherwise `false`.

#### `contains(T item)`
```solix
bool contains(T item)
```
Returns `true` if an element matching `item` exists in the collection. Equality semantics depend on the implementation (defaulting to `Collections::are_equal<T>`, custom equality in `HashSet`, or comparator-based equality in `TreeSet`).

#### `to_string()`
```solix
String to_string()
```
Returns a formatted `String` representation of the collection (typically `"[a, b, c]"` via `Collections::to_string<T>`).

---

## Interface `ICollection<T>`

```solix
public interface ICollection<T> extends IReadOnlyCollection<T>
```

Mutable collection supporting element addition, removal by value, clearing, and array export.

### Methods

#### `add(T item)`
```solix
void add(T item)
```
Inserts `item` into the collection. For positional lists, deques, and queues, this appends to the back; for `Stack`, it pushes onto the top; for `CircularBuffer`, it writes (overwriting the oldest element if full).

#### `remove(T item)`
```solix
bool remove(T item)
```
Removes the first element matching `item`. Returns `true` if an element was found and removed, or `false` if no match existed.

#### `clear()`
```solix
void clear()
```
Removes all elements from the collection so `size() == 0` and `is_empty() == true`. Backing storage capacity is generally retained.

#### `to_array()`
```solix
T[] to_array()
```
Allocates and returns a new array of length `size()` containing all elements. Mutating the returned array does not affect the collection.

---

## Interface `IList<T>`

```solix
public interface IList<T> extends ICollection<T>
```

Ordered, zero-based indexed sequence supporting positional reads, updates, insertions, removals, and searching.

### Methods

#### `get(int32 index)`
```solix
T get(int32 index)
```
Returns the element at zero-based position `index`.
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index >= size()`.

#### `set(int32 index, T item)`
```solix
T set(int32 index, T item)
```
Replaces the element at `index` with `item` and returns the previously stored element.
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index >= size()`.

#### `insert(int32 index, T item)`
```solix
void insert(int32 index, T item)
```
Inserts `item` at `index`, shifting existing elements at positions `>= index` one slot to the right. Inserting at `index == size()` appends to the end.
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index > size()`.

#### `remove_at(int32 index)`
```solix
T remove_at(int32 index)
```
Removes and returns the element at `index`, shifting subsequent elements one slot to the left.
- **Throws:** `IndexOutOfBoundsException` if `index < 0 || index >= size()`.

#### `index_of(T item)`
```solix
int32 index_of(T item)
```
Returns the zero-based index of the first element equal to `item` (per `Collections::are_equal<T>`), or `-1` if no match exists.

---

## Interface `IDeque<T>`

```solix
public interface IDeque<T> extends ICollection<T>
```

Double-ended queue supporting insertion, removal, and inspection at both the front and back ends.

### Methods

#### `add_first(T item)`
```solix
void add_first(T item)
```
Inserts `item` at the front of the deque.

#### `add_last(T item)`
```solix
void add_last(T item)
```
Inserts `item` at the back of the deque.

#### `remove_first()`
```solix
T remove_first()
```
Removes and returns the front element.
- **Throws:** `NoSuchElementException` if the deque is empty.

#### `remove_last()`
```solix
T remove_last()
```
Removes and returns the back element.
- **Throws:** `NoSuchElementException` if the deque is empty.

#### `peek_first()`
```solix
T peek_first()
```
Returns the front element without removing it.
- **Throws:** `NoSuchElementException` if the deque is empty.

#### `peek_last()`
```solix
T peek_last()
```
Returns the back element without removing it.
- **Throws:** `NoSuchElementException` if the deque is empty.

---

## Interface `ISet<T>`

```solix
public interface ISet<T> extends IReadOnlyCollection<T>
```

Collection of unique elements supporting standard in-place set algebra and subset/superset predicates.

### Methods

#### `add(T item)`
```solix
bool add(T item)
```
Adds `item` if it is not already present. Returns `true` if the set changed, or `false` if an equivalent element was already contained.

#### `remove(T item)`
```solix
bool remove(T item)
```
Removes `item` if present. Returns `true` if removed, or `false` otherwise.

#### `clear()`
```solix
void clear()
```
Removes all elements from the set.

#### `to_array()`
```solix
T[] to_array()
```
Returns a new array containing all elements currently in the set.

#### `union_with(ISet<T> other)`
```solix
void union_with(ISet<T> other)
```
Mutates this set in place to contain all elements in either `this` or `other`. Standard implementations treat `other == null` as a no-op.

#### `intersect_with(ISet<T> other)`
```solix
void intersect_with(ISet<T> other)
```
Mutates this set in place to retain only elements present in both `this` and `other`. Standard implementations clear `this` if `other == null`.

#### `difference_with(ISet<T> other)`
```solix
void difference_with(ISet<T> other)
```
Mutates this set in place by removing all elements present in `other`. Standard implementations treat `other == null` as a no-op.

#### `is_subset_of(ISet<T> other)`
```solix
bool is_subset_of(ISet<T> other)
```
Returns `true` if every element of `this` is also contained in `other`. Standard implementations return `false` if `other == null`.

#### `is_superset_of(ISet<T> other)`
```solix
bool is_superset_of(ISet<T> other)
```
Returns `true` if every element of `other` is also contained in `this`. Standard implementations return `true` if `other == null`.

---

## Interface `IMap<K, V>`

```solix
public interface IMap<K, V> extends IStringable
```

Associative container mapping unique keys of type `K` to values of type `V`.

### Methods

#### `size()`
```solix
int32 size()
```
Returns the number of key-value entries currently in the map.

#### `is_empty()`
```solix
bool is_empty()
```
Returns `true` if `size() == 0`, otherwise `false`.

#### `clear()`
```solix
void clear()
```
Removes all key-value entries from the map.

#### `contains_key(K key)`
```solix
bool contains_key(K key)
```
Returns `true` if an entry with `key` exists in the map.

#### `contains_value(V value)`
```solix
bool contains_value(V value)
```
Returns `true` if at least one entry maps to a value equal to `value`.

#### `get(K key)`
```solix
V get(K key)
```
Returns the value associated with `key`.
- **Throws:** `KeyNotFoundException` if `key` is not present.

#### `get_or_default(K key, V default_val)`
```solix
V get_or_default(K key, V default_val)
```
Returns the value associated with `key`, or `default_val` if `key` is not present.

#### `put(K key, V value)`
```solix
void put(K key, V value)
```
Associates `value` with `key`, overwriting the existing value if `key` is already in the map.

#### `remove(K key)`
```solix
V remove(K key)
```
Removes the entry for `key` if present and returns its previous value, or `default(V)` if `key` was absent.

#### `keys()`
```solix
List<K> keys()
```
Returns a new snapshot `List<K>` of all keys in the map.

#### `values()`
```solix
List<V> values()
```
Returns a new snapshot `List<V>` of all values in the map.

#### `entries()`
```solix
List<KeyValuePair<K, V>> entries()
```
Returns a new snapshot `List<KeyValuePair<K, V>>` of all key-value pairs in the map.

## Example

```solix
import solix.collections.IIterator;
import solix.collections.IReadOnlyCollection;
import solix.collections.List;
import solix.collections.TreeSet;

int32 count_items<T>(IReadOnlyCollection<T> col) {
    int32 n = 0;
    IIterator<T> it = col.iterator();
    while (it.has_next()) {
        it.next();
        n = n + 1;
    }
    return n;
}

List<int32> list = List::of<int32>(1, 2, 3);
TreeSet<int32> set = new TreeSet<int32>();
set.add(10);
set.add(20);

int32 total = count_items<int32>(list) + count_items<int32>(set); // 5
```
