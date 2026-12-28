# `Queue`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/Queue.slx`

## Class `Queue<T>`

```solix
public class Queue<T> implements ICollection<T>, IIterable<T>, IStringable
```

### Public Methods & Constructors

```solix
public Queue();
public Queue(int32 initial_capacity);
public int32 size();
public bool is_empty();
public void clear();
public void enqueue(T item);
public void add(T item);
public T dequeue();
public T peek();
public bool contains(T item);
public bool remove(T item);
public T[] to_array();
public IIterator<T> iterator();
public String to_string();
```
