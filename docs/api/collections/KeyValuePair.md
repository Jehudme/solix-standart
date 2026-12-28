# `KeyValuePair`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/KeyValuePair.slx`

## Overview

`KeyValuePair<K, V>` is a lightweight container representing a single key-value mapping. It is primarily returned as a snapshot item by `IMap<K, V>.entries()` (in both [`HashMap<K, V>`](HashMap.md) and [`TreeMap<K, V>`](TreeMap.md)).

- **Space complexity:** $O(1)$ per instance (two fields: `key` and `value`).
- **Time complexity:** Construction, field/getter access, and formatting are all $O(1)$ (excluding stringification cost of `K` and `V`).
- **Mutability:** Both `key` and `value` are `public` mutable fields. Modifying a `KeyValuePair` returned by `entries()` does **not** mutate the originating map, because `entries()` constructs fresh `KeyValuePair` instances.

> [!NOTE]
> `KeyValuePair<K, V>` implements only `IStringable`. It does not implement `IEquatable`, `IComparable`, or `IHashable`. If you store `KeyValuePair` instances inside another collection, equality defaults to reference identity unless you supply a custom equality callback or comparator.

---

## Class `KeyValuePair<K, V>`

```solix
public class KeyValuePair<K, V> implements IStringable
```

### Public Fields

| Field | Type | Description |
| :--- | :--- | :--- |
| `key` | `K` | The key component of the pair. Public and mutable. |
| `value` | `V` | The value component of the pair. Public and mutable. |

### Constructors

#### `KeyValuePair(K key, V value)`
```solix
public KeyValuePair(K key, V value)
```
Creates a new key-value pair storing the given `key` and `value`. Either argument may be `null`.
- **Complexity:** $O(1)$.

### Public Methods

#### `get_key()`
```solix
public K get_key()
```
Returns `this.key`.
- **Complexity:** $O(1)$.

#### `get_value()`
```solix
public V get_value()
```
Returns `this.value`.
- **Complexity:** $O(1)$.

#### `to_string()`
```solix
public String to_string()
```
Formats the pair as `"[<key>: <value>]"` (note the square brackets rather than curly braces or parentheses).
- **Complexity:** $O(\text{format}(K) + \text{format}(V))$.

## Example

```solix
import solix.collections.HashMap;
import solix.collections.KeyValuePair;
import solix.collections.List;
import solix.core.String;

HashMap<String, int32> scores = new HashMap<String, int32>();
scores.put(new String("alice"), 100);
scores.put(new String("bob"), 85);

List<KeyValuePair<String, int32>> entries = scores.entries();
for (int32 i = 0; i < entries.size(); i = i + 1) {
    KeyValuePair<String, int32> pair = entries.get(i);
    String line = pair.to_string(); // e.g. "[alice: 100]"
}
```
