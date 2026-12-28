# `HashSet`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/HashSet.slx`

## Class `HashSetIterator<T>`

```solix
public class HashSetIterator<T> implements IIterator<T>
```

### Public Methods & Constructors

```solix
public HashSetIterator(List<T> keys);
public bool has_next();
public T next();
```

## Class `HashSet<T>`

```solix
public class HashSet<T> implements ISet<T>, IReadOnlyCollection<T>, IIterable<T>, IStringable
```

### Public Methods & Constructors

```solix
public HashSet();
public HashSet(int32 initial_capacity);
public HashSet(int32(*)(T) hasher);
public HashSet(int32 initial_capacity, int32(*)(T) hasher);
public HashSet(int32(*)(T) hasher, bool(*)(T, T) key_equality);
public HashSet(int32 initial_capacity, int32(*)(T) hasher, bool(*)(T, T) key_equality);
public HashSet(T[] items);
public HashSet(ICollection<T> other_collection);
public int32 size();
public bool is_empty();
public void clear();
public bool contains(T item);
public bool add(T item);
public bool remove(T item);
public T[] to_array();
public List<T> to_list();
public IIterator<T> iterator();
public void for_each(void(*)(T) action_callback);
public void union_with(HashSet<T> other_set);
public void union_with(ISet<T> other_set);
public void intersect_with(HashSet<T> other_set);
public void intersect_with(ISet<T> other_set);
public void difference_with(HashSet<T> other_set);
public void difference_with(ISet<T> other_set);
public bool is_subset_of(HashSet<T> other_set);
public bool is_subset_of(ISet<T> other_set);
public bool is_superset_of(HashSet<T> other_set);
public bool is_superset_of(ISet<T> other_set);
public String to_string();
```
