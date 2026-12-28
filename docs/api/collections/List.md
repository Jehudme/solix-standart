# `List`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/List.slx`

## Class `ListIterator<T>`

```solix
public class ListIterator<T> implements IIterator<T>
```

### Public Methods & Constructors

```solix
public ListIterator(T[] data_array, int32 element_count);
public bool has_next();
public T next();
```

## Class `List<T>`

```solix
public class List<T> implements IList<T>, ICollection<T>, IIterable<T>, IStringable
```

### Fields

```solix
public T[] data;
public int32 count;
```

### Public Methods & Constructors

```solix
public List();
public List(int32 initial_capacity);
public List(T[] initial_items);
public List(ICollection<T> other_collection);
public static List<T> of<T, args...>(args... items);
public int32 size();
public int32 capacity();
public bool is_empty();
public void clear();
public T[] to_array();
public void ensure_capacity(int32 minimum_capacity);
public void shrink_to_fit();
public T get(int32 index);
public T set(int32 index, T item);
public T operator[](int32 index);
public void operator[](int32 index, T item);
public void add(T item);
public void insert(int32 index, T item);
public T remove_at(int32 index);
public bool remove(T item);
public int32 index_of(T item);
public bool contains(T item);
public List<T> sub_list(int32 start_index, int32 count_to_take);
public void reverse();
public void for_each(void(*)(T) action);
public List<T> filter(bool(*)(T) predicate);
public List<U> map<U>(U(*)(T) transform);
public T reduce(T initial_value, T(*)(T, T) accumulator);
public T reduce(T(*)(T, T) accumulator);
public bool any(bool(*)(T) predicate);
public bool all(bool(*)(T) predicate);
public int32 count_if(bool(*)(T) predicate);
public Optional<T> find(bool(*)(T) predicate);
public void sort(int32(*)(T, T) comparator);
public IIterator<T> iterator();
public String to_string();
```
