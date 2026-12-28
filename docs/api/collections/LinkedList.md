# `LinkedList`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/LinkedList.slx`

## Class `LinkedListNode<T>`

```solix
public class LinkedListNode<T>
```

### Fields

```solix
public T value;
public weak LinkedListNode<T> previous_node;
public LinkedListNode<T> next_node;
```

### Public Methods & Constructors

```solix
public LinkedListNode(T initial_value);
```

## Class `LinkedListIterator<T>`

```solix
public class LinkedListIterator<T> implements IIterator<T>
```

### Public Methods & Constructors

```solix
public LinkedListIterator(LinkedListNode<T> head_node);
public bool has_next();
public T next();
```

## Class `LinkedList<T>`

```solix
public class LinkedList<T> implements IList<T>, IDeque<T>, ICollection<T>, IIterable<T>, IStringable
```

### Fields

```solix
public LinkedListNode<T> head_node;
public LinkedListNode<T> tail_node;
public int32 element_count;
```

### Public Methods & Constructors

```solix
public LinkedList();
public LinkedList(T[] initial_items);
public int32 size();
public bool is_empty();
public void clear();
public void add_first(T item);
public void add_last(T item);
public void push_front(T item);
public void push_back(T item);
public T remove_first();
public T remove_last();
public T pop_front();
public T pop_back();
public T peek_first();
public T peek_last();
public void add(T item);
public T get(int32 index);
public T set(int32 index, T item);
public void insert(int32 index, T item);
public T remove_at(int32 index);
public bool remove(T item);
public int32 index_of(T item);
public bool contains(T item);
public T[] to_array();
public void reverse();
public LinkedList<T> filter(bool(*)(T) predicate);
public LinkedList<U> map<U>(U(*)(T) transform);
public void for_each(void(*)(T) action);
public IIterator<T> iterator();
public String to_string();
```
