# `Stack`

> [!NOTE]
> Package: `solix.collections` · Source: `src/collections/Stack.slx`

## Class `StackIterator<T>`

```solix
public class StackIterator<T> implements IIterator<T>
```

### Public Methods & Constructors

```solix
public StackIterator(Stack<T> stack_ref);
public bool has_next();
public T next();
```

## Class `Stack<T>`

```solix
public class Stack<T> implements ICollection<T>, IIterable<T>, IStringable
```

### Public Methods & Constructors

```solix
public Stack();
public Stack(int32 initial_capacity);
public int32 size();
public bool is_empty();
public void clear();
public void push(T item);
public void add(T item);
public T pop();
public T peek();
public T get(int32 index);
public bool contains(T item);
public bool remove(T item);
public T[] to_array();
public IIterator<T> iterator();
public String to_string();
```
