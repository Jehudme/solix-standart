# `TreeMap`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/TreeMap.slx`

## Overview

`TreeMap<K, V>` is an ordered key-value map implementing `IMap<K, V>` as a **self-balancing AVL tree**. Every node tracks its height and maintains a strict balance factor in $\{-1, 0, 1\}$ using left/right rotations, guaranteeing **worst-case $O(\log n)$** lookup, insertion, deletion, and ordered neighbor queries. Parent references use `weak` pointers to prevent reference-counting cycles, and the destructor calls `clear()`.

### Complexity

| Operation | Time (Worst Case) | Space | Notes |
| :--- | :--- | :--- | :--- |
| `size`, `is_empty` | $O(1)$ | $O(1)$ | Cached `entry_count` |
| `contains_key`, `get`, `get_or_default`, `put`, `remove` | $O(\log n)$ | $O(1)$ | Strict AVL balance (no resize spikes) |
| `first_key`, `last_key`, `floor_key`, `ceiling_key`, `lower_key`, `higher_key` | $O(\log n)$ | $O(1)$ | Iterative tree walk |
| `contains_value` | $O(n)$ | $O(n)$ | Materializes `this.values()` then scans linearly |
| `keys`, `values`, `entries`, `to_string` | $O(n)$ | $O(n)$ | In-order sorted snapshot |
| `for_each` | $O(n)$ | $O(\log n)$ stack | In-order recursive traversal |
| `clear` | $O(n)$ | $O(\log n)$ stack | Recursively nulls node links |

**When to choose `TreeMap<K, V>` over siblings:**
- Prefer `TreeMap<K, V>` over [`HashMap<K, V>`](HashMap.md) when you need keys kept in sorted order, deterministic in-order iteration, worst-case $O(\log n)$ bounds (immune to hash-collision attacks), or range/neighbor queries (`floor_key`, `ceiling_key`, `lower_key`, `higher_key`).
- Prefer [`HashMap<K, V>`](HashMap.md) for maximum average-case throughput when ordering is unnecessary.

> [!NOTE]
> The source file also defines a **package-private** node class `TreeMapNode<K, V>` (`key`, `value`, `height`, `left_child`, `right_child`, `weak parent_node`). It is internal to `solix.collections` and not part of the public API.

> [!WARNING]
> Keys must define a strict weak, consistent total ordering via either the custom comparator or [`Collections::compare_values<K>`](Collections.md). Do **not** mutate a key in a way that changes its sort order after inserting it. With the default comparator, `null` is allowed as a key and sorts **first** (smallest).

---

## Class `TreeMap<K, V>`

```solix
public class TreeMap<K, V> implements IMap<K, V>, IStringable
```

### Constructors & Destructor

#### `TreeMap()`
```solix
public TreeMap()
```
Creates an empty AVL map ordering keys via `Collections::compare_values<K>`.

#### `TreeMap(int32(*)(K, K) comparator)`
```solix
public TreeMap(int32(*)(K, K) comparator)
```
Creates an empty AVL map ordering keys with `comparator`. Returning `< 0` means the first key precedes the second; `0` treats the two keys as equal (causing `put` to update the existing node's value). Passing `null` falls back to `Collections::compare_values<K>`.

#### `~TreeMap()`
```solix
~TreeMap()
```
Calls `clear()` to unlink all tree nodes upon destruction.

### Standard Map Operations

#### `size()`
```solix
public int32 size()
```
Returns the number of entries in the tree.

#### `is_empty()`
```solix
public bool is_empty()
```
Returns `entry_count == 0`.

#### `clear()`
```solix
public void clear()
```
Recursively clears `left_child`, `right_child`, and `parent_node` links across the tree, sets `root_node = null`, and resets `entry_count = 0`. Because AVL trees have height $\le 1.44 \log_2(n + 2)$, recursion depth is always bounded to $O(\log n)$.

#### `contains_key(K lookup_key)`
```solix
public bool contains_key(K lookup_key)
```
Returns `true` if a key comparing equal (`0`) to `lookup_key` exists.

#### `contains_value(V target_value)`
```solix
public bool contains_value(V target_value)
```
Returns `true` if any entry has a value equal to `target_value` (per `Collections::are_equal<V>`).

> [!NOTE]
> `contains_value` calls `this.values().contains(target_value)`, allocating a temporary `List<V>` of size $n$ before scanning it linearly.

#### `get(K lookup_key)`
```solix
public V get(K lookup_key)
```
Returns the value associated with `lookup_key`.
- **Throws:** `KeyNotFoundException("Key not found in TreeMap")` if absent.

#### `get_or_default(K lookup_key, V default_val)`
```solix
public V get_or_default(K lookup_key, V default_val)
```
Returns the value associated with `lookup_key`, or `default_val` if absent.

#### `put(K insert_key, V insert_value)`
```solix
public void put(K insert_key, V insert_value)
```
Inserts `(insert_key, insert_value)` and rebalances ancestor nodes. If a key comparing equal (`0`) already exists, updates its value in place without replacing the stored key object.

#### `remove(K target_key)`
```solix
public V remove(K target_key)
```
Removes the entry matching `target_key`, rebalances ancestors, and returns its previous value. If the removed node has two children, its in-order successor's key and value are copied into it before unlinking the successor.
- **Missing key:** Returns `default(V)` (does **not** throw).

### Ordered & Neighbor Queries

All six ordered query methods run in $O(\log n)$ worst-case time and throw `NoSuchElementException` when no matching key exists.

#### `first_key()`
```solix
public K first_key()
```
Returns the smallest key in the map.
- **Throws:** `NoSuchElementException("TreeMap is empty")` if empty.

#### `last_key()`
```solix
public K last_key()
```
Returns the largest key in the map.
- **Throws:** `NoSuchElementException("TreeMap is empty")` if empty.

#### `floor_key(K target_key)`
```solix
public K floor_key(K target_key)
```
Returns the greatest key **$\le$ `target_key`**.
- **Throws:** `NoSuchElementException("No floor key found")` if empty or all keys are strictly greater than `target_key`.

#### `ceiling_key(K target_key)`
```solix
public K ceiling_key(K target_key)
```
Returns the least key **$\ge$ `target_key`**.
- **Throws:** `NoSuchElementException("No ceiling key found")` if empty or all keys are strictly less than `target_key`.

#### `lower_key(K target_key)`
```solix
public K lower_key(K target_key)
```
Returns the greatest key **strictly $<$ `target_key`**.
- **Throws:** `NoSuchElementException("No lower key found")` if none exists.

#### `higher_key(K target_key)`
```solix
public K higher_key(K target_key)
```
Returns the least key **strictly $>$ `target_key`**.
- **Throws:** `NoSuchElementException("No higher key found")` if none exists.

### Snapshot & Traversal Methods

#### `keys()`
```solix
public List<K> keys()
```
Returns a new `List<K>` containing all keys in ascending sorted order.

#### `values()`
```solix
public List<V> values()
```
Returns a new `List<V>` containing all values ordered by their corresponding keys (ascending).

#### `entries()`
```solix
public List<KeyValuePair<K, V>> entries()
```
Returns a new `List<KeyValuePair<K, V>>` of fresh key-value pairs in ascending key order.

#### `for_each(void(*)(K, V) action_callback)`
```solix
public void for_each(void(*)(K, V) action_callback)
```
Performs an in-order traversal calling `action_callback(key, value)` in ascending key order. Silently returns if `action_callback == null`.

#### `to_string()`
```solix
public String to_string()
```
Formats entries as `"{k1: v1, k2: v2}"` in ascending key order.

## Example

```solix
import solix.collections.TreeMap;
import solix.core.String;

TreeMap<int32, String> versions = new TreeMap<int32, String>();
versions.put(3, new String("v3"));
versions.put(1, new String("v1"));
versions.put(5, new String("v5"));

int32 first = versions.first_key();    // 1
int32 floor = versions.floor_key(4);   // 3
int32 ceil = versions.ceiling_key(4);  // 5
// versions.to_string() => "{1: v1, 3: v3, 5: v5}"
```
