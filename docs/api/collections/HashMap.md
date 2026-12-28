# `HashMap`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/HashMap.slx`

## Overview

`HashMap<K, V>` is an unordered associative map implementing `IMap<K, V>` using **separate chaining** (linked-list buckets). It maintains a target load factor of **`0.75`** (`resize_threshold = (capacity / 4) * 3`), doubling the bucket array whenever `entry_count >= resize_threshold` up to a cap of `1073741824` ($2^{30}$).

### Complexity

| Operation | Time (Average) | Time (Worst) | Space | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `size`, `is_empty` | $O(1)$ | $O(1)$ | $O(1)$ | Cached `entry_count` |
| `contains_key`, `get`, `get_or_default`, `remove` | $O(1)$ | $O(n)$ | $O(1)$ | Worst case if all keys collide in one bucket |
| `put` | $O(1)$ amortized | $O(n)$ | $O(1)$ amortized | Doubles table on threshold; reuses cached `hash_code` |
| `contains_value` | $O(\text{capacity} + n)$ | $O(\text{capacity} + n)$ | $O(1)$ | Full table scan using `Collections::are_equal<V>` |
| `clear` | $O(\text{capacity})$ | $O(\text{capacity})$ | $O(1)$ | Nulls all bucket heads; retains table capacity |
| `keys`, `values`, `entries` | $O(\text{capacity} + n)$ | $O(\text{capacity} + n)$ | $O(n)$ | Snapshot `List` in unspecified bucket order |
| `for_each`, `to_string` | $O(\text{capacity} + n)$ | $O(\text{capacity} + n)$ | $O(1)$ / $O(n)$ | Unspecified bucket order |

**When to choose `HashMap<K, V>` over siblings:**
- Prefer `HashMap<K, V>` for general key-value lookups when key order does not matter.
- Prefer [`TreeMap<K, V>`](TreeMap.md) when you need sorted keys, deterministic iteration order, worst-case $O(\log n)$ guarantees, or neighbor queries (`floor_key`, `ceiling_key`, `lower_key`, `higher_key`).

### Hashing & Equality Semantics

For any non-null key, `HashMap` computes a non-negative 31-bit hash (`& 0x7FFFFFFF`) using this precedence:
1. If a key is `null`, its hash is always `0` (`custom_hasher` is **not** called for `null`).
2. If a custom `hasher` was provided, calls `custom_hasher(key) & 0x7FFFFFFF`.
3. Else if `key instanceof String`, calls `((String)key).hash_code() & 0x7FFFFFFF`.
4. Else if `key instanceof IHashable`, calls `((IHashable)key).hash_code() & 0x7FFFFFFF`.
5. Else calls `Primitives::hash_any<K>(key) & 0x7FFFFFFF`.

Key equality checks the custom `key_equality` callback if supplied; otherwise it delegates to [`Collections::are_equal<K>`](Collections.md).

> [!WARNING]
> - **Mutating a key** after inserting it breaks its cached `hash_code` and bucket placement, making it unreachable via `get`, `contains_key`, or `remove`.
> - **`null` keys are supported**, and `custom_hasher` is skipped for `null`, but a custom `key_equality` callback **will** still be called with `null` when comparing against entries in bucket `0`.
> - **Custom reference keys** that do not implement `IEquatable<K>` will only match by reference identity unless you supply `key_equality`.
> - **Iteration order is unspecified** and changes whenever the table resizes (new entries are prepended to bucket heads).

> [!NOTE]
> The source file also defines a **package-private** node class `HashMapEntry<K, V>` (`key`, `value`, `hash_code`, `next_entry`). It is internal to `solix.collections` and not part of the public API.

---

## Class `HashMap<K, V>`

```solix
public class HashMap<K, V> implements IMap<K, V>, IStringable
```

### Constructors

All constructors that accept `initial_capacity` clamp values `< 4` up to `4` without throwing, and compute `resize_threshold = (capacity / 4) * 3` using integer division (e.g., capacity `4` → threshold `3`, capacity `7` → threshold `3`, capacity `16` → threshold `12`).

| Constructor | Capacity | Hasher | Key Equality |
| :--- | :--- | :--- | :--- |
| `public HashMap()` | `16` | Default | `Collections::are_equal<K>` |
| `public HashMap(int32 initial_capacity)` | `max(4, initial_capacity)` | Default | `Collections::are_equal<K>` |
| `public HashMap(int32(*)(K) hasher)` | `16` | `hasher` | `Collections::are_equal<K>` |
| `public HashMap(int32 initial_capacity, int32(*)(K) hasher)` | `max(4, initial_capacity)` | `hasher` | `Collections::are_equal<K>` |
| `public HashMap(int32(*)(K) hasher, bool(*)(K, K) key_equality)` | `16` | `hasher` | `key_equality` |
| `public HashMap(int32 initial_capacity, int32(*)(K) hasher, bool(*)(K, K) key_equality)` | `max(4, initial_capacity)` | `hasher` | `key_equality` |

### Public Methods

#### `size()`
```solix
public int32 size()
```
Returns the number of key-value entries currently stored.

#### `is_empty()`
```solix
public bool is_empty()
```
Returns `entry_count == 0`.

#### `clear()`
```solix
public void clear()
```
Nulls every bucket pointer and resets `entry_count` to `0`. Retains the current bucket array capacity (does not shrink).

#### `contains_key(K lookup_key)`
```solix
public bool contains_key(K lookup_key)
```
Returns `true` if an entry matching `lookup_key` exists in the map. Supports `null` keys.

#### `contains_value(V target_value)`
```solix
public bool contains_value(V target_value)
```
Scans all buckets and returns `true` if any entry's value satisfies `Collections::are_equal<V>(entry.value, target_value)`.

#### `get(K lookup_key)`
```solix
public V get(K lookup_key)
```
Returns the value associated with `lookup_key`.
- **Throws:** `KeyNotFoundException("Key not found in HashMap")` if `lookup_key` is absent.

#### `get_or_default(K lookup_key, V default_val)`
```solix
public V get_or_default(K lookup_key, V default_val)
```
Returns the value associated with `lookup_key`, or `default_val` if absent. Does not modify the map.

#### `put(K insert_key, V insert_value)`
```solix
public void put(K insert_key, V insert_value)
```
Inserts `(insert_key, insert_value)` into the map. If an equal key already exists, updates its value in place (keeping the existing key reference). Prepends new entries to the bucket head and triggers a table resize (doubling capacity) when `entry_count >= resize_threshold`.
- **Throws:** `OutOfMemoryException("HashMap maximum capacity exceeded")` if resizing is required when capacity is already `>= 1073741824`.

#### `remove(K target_key)`
```solix
public V remove(K target_key)
```
Removes the entry for `target_key` if present and returns its previous value. If `target_key` is not found, returns `default(V)` (does **not** throw). Never shrinks the bucket table.

#### `keys()`
```solix
public List<K> keys()
```
Returns a new snapshot `List<K>` of all keys in unspecified bucket order.

#### `values()`
```solix
public List<V> values()
```
Returns a new snapshot `List<V>` of all values in unspecified bucket order.

#### `entries()`
```solix
public List<KeyValuePair<K, V>> entries()
```
Returns a new snapshot `List<KeyValuePair<K, V>>` of fresh [`KeyValuePair<K, V>`](KeyValuePair.md) instances in unspecified bucket order.

#### `for_each(void(*)(K, V) action_callback)`
```solix
public void for_each(void(*)(K, V) action_callback)
```
Invokes `action_callback(key, value)` for every entry in unspecified bucket order. Silently returns if `action_callback == null`.

> [!TIP]
> Prefer `for_each` over `entries()` when you only need to inspect entries—it avoids allocating a snapshot `List` and a `KeyValuePair` object for every entry.

#### `to_string()`
```solix
public String to_string()
```
Formats entries as `"{k1: v1, k2: v2}"` in unspecified bucket order.

## Example

```solix
import solix.collections.HashMap;
import solix.core.String;

HashMap<String, int32> counts = new HashMap<String, int32>();
counts.put(new String("apple"), 3);
counts.put(new String("banana"), 5);

int32 apples = counts.get(new String("apple"));                  // 3
int32 pears = counts.get_or_default(new String("pear"), 0);      // 0
int32 removed = counts.remove(new String("banana"));             // 5
```
