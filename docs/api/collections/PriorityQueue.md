# `PriorityQueue`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/PriorityQueue.slx`

## Class `PriorityQueueIterator<T>`

```solix
public class PriorityQueueIterator<T> implements IIterator<T>
```

### Public Methods & Constructors

```solix
public PriorityQueueIterator(List<T> heap);
public bool has_next();
public T next();
```

## Class `PriorityQueue<T>`

```solix
public class PriorityQueue<T> implements IReadOnlyCollection<T>, IIterable<T>, IStringable
```

### Public Methods & Constructors

```solix
public PriorityQueue();
public PriorityQueue(int32(*)(T, T) comparator);
public void enqueue(T item);
public void push(T item);
public T dequeue();
public T pop();
public T peek();
public int32 size();
public bool is_empty();
public void clear();
public T[] to_array();
public bool contains(T item);
public void for_each(void(*)(T) action_callback);
public IIterator<T> iterator();
public String to_string();
```
