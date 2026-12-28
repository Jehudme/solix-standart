# `CircularBuffer`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/CircularBuffer.slx`

## Class `CircularBufferIterator<T>`

```solix
public class CircularBufferIterator<T> implements IIterator<T>
```

### Public Methods & Constructors

```solix
public CircularBufferIterator(CircularBuffer<T> buffer_ref);
public bool has_next();
public T next();
```

## Class `CircularBuffer<T>`

```solix
public class CircularBuffer<T> implements ICollection<T>, IIterable<T>, IStringable
```

### Public Methods & Constructors

```solix
public CircularBuffer(int32 fixed_capacity);
public int32 capacity();
public int32 size();
public bool is_empty();
public bool is_full();
public void clear();
public void write(T item);
public void add(T item);
public T read();
public T peek();
public T get(int32 index);
public bool contains(T item);
public bool remove(T item);
public T[] to_array();
public IIterator<T> iterator();
public String to_string();
```
