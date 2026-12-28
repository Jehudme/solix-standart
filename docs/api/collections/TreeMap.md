# `TreeMap`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/TreeMap.slx`

## Class `TreeMapNode<K, V>`

```solix
public class TreeMapNode<K, V>
```

### Fields

```solix
public K key;
public V value;
public int32 height;
```

### Public Methods & Constructors

```solix
public TreeMapNode(K initial_key, V initial_value, TreeMapNode<K, V> initial_parent);
```

## Class `TreeMap<K, V>`

```solix
public class TreeMap<K, V> implements IMap<K, V>, IStringable
```

### Public Methods & Constructors

```solix
public TreeMap();
public TreeMap(int32(*)(K, K) comparator);
public int32 size();
public bool is_empty();
public void clear();
public bool contains_key(K lookup_key);
public bool contains_value(V target_value);
public V get(K lookup_key);
public V get_or_default(K lookup_key, V default_val);
public void put(K insert_key, V insert_value);
public V remove(K target_key);
public K first_key();
public K last_key();
public K floor_key(K target_key);
public K ceiling_key(K target_key);
public K lower_key(K target_key);
public K higher_key(K target_key);
public List<K> keys();
public List<V> values();
public List<KeyValuePair<K, V>> entries();
public void for_each(void(*)(K, V) action_callback);
public String to_string();
```
