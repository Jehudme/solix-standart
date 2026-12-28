# `HashMap`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/HashMap.slx`

## Class `HashMapEntry<K, V>`

```solix
public class HashMapEntry<K, V>
```

### Fields

```solix
public K key;
public V value;
public int32 hash_code;
```

### Public Methods & Constructors

```solix
public HashMapEntry(K initial_key, V initial_value, int32 initial_hash, HashMapEntry<K, V> next_node);
```

## Class `HashMap<K, V>`

```solix
public class HashMap<K, V> implements IMap<K, V>, IStringable
```

### Public Methods & Constructors

```solix
public HashMap();
public HashMap(int32 initial_capacity);
public HashMap(int32(*)(K) hasher);
public HashMap(int32 initial_capacity, int32(*)(K) hasher);
public HashMap(int32(*)(K) hasher, bool(*)(K, K) key_equality);
public HashMap(int32 initial_capacity, int32(*)(K) hasher, bool(*)(K, K) key_equality);
public int32 size();
public bool is_empty();
public void clear();
public bool contains_key(K lookup_key);
public bool contains_value(V target_value);
public V get(K lookup_key);
public V get_or_default(K lookup_key, V default_val);
public void put(K insert_key, V insert_value);
public V remove(K target_key);
public List<K> keys();
public List<V> values();
public List<KeyValuePair<K, V>> entries();
public void for_each(void(*)(K, V) action_callback);
public String to_string();
```
