# `TreeSet`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/TreeSet.slx`

## Class `TreeSetIterator<T>`

```solix
public class TreeSetIterator<T> implements IIterator<T>
```

### Public Methods & Constructors

```solix
public TreeSetIterator(List<T> keys);
public bool has_next();
public T next();
```

## Class `TreeSet<T>`

```solix
public class TreeSet<T> implements ISet<T>, IReadOnlyCollection<T>, IIterable<T>, IStringable
```

### Public Methods & Constructors

```solix
public TreeSet();
public TreeSet(int32(*)(T, T) comparator);
public TreeSet(T[] items);
public TreeSet(ICollection<T> other_collection);
public int32 size();
public bool is_empty();
public void clear();
public bool contains(T item);
public bool add(T item);
public bool remove(T item);
public T first();
public T last();
public TreeSet<T> subset(T from_element, T to_element);
public T[] to_array();
public List<T> to_list();
public IIterator<T> iterator();
public void for_each(void(*)(T) action_callback);
public void union_with(TreeSet<T> other_set);
public void union_with(ISet<T> other_set);
public void intersect_with(TreeSet<T> other_set);
public void intersect_with(ISet<T> other_set);
public void difference_with(TreeSet<T> other_set);
public void difference_with(ISet<T> other_set);
public bool is_subset_of(TreeSet<T> other_set);
public bool is_subset_of(ISet<T> other_set);
public bool is_superset_of(TreeSet<T> other_set);
public bool is_superset_of(ISet<T> other_set);
public String to_string();
```
