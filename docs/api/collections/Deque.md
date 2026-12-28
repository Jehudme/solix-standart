# `Deque`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/Deque.slx`

## Class `DequeIterator<T>`

```solix
public class DequeIterator<T> implements IIterator<T>
```

### Public Methods & Constructors

```solix
public DequeIterator(Deque<T> deque_ref);
public bool has_next();
public T next();
```

## Class `Deque<T>`

```solix
public class Deque<T> implements IDeque<T>, ICollection<T>, IIterable<T>, IStringable
```

### Fields

```solix
public T[] buffer;
public int32 head_index;
public int32 tail_index;
public int32 count;
```

### Public Methods & Constructors

```solix
public Deque();
public Deque(int32 initial_capacity);
public int32 size();
public bool is_empty();
public void clear();
public void add_first(T item);
public void add_last(T item);
public void push_front(T item);
public void push_back(T item);
public void add(T item);
public T remove_first();
public T remove_last();
public T pop_front();
public T pop_back();
public T peek_first();
public T peek_last();
public T get(int32 index);
public bool contains(T item);
public bool remove(T item);
public T[] to_array();
public IIterator<T> iterator();
public String to_string();
```
