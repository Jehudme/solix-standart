# `Channel`

> [!NOTE]
> Package: `solix.sync` · Source: `src/sync/Channel.slx`

## Class `Channel<T>`

```solix
public class Channel<T>
```

### Public Methods & Constructors

```solix
public Channel();
public Channel(int32 capacity);
public void send(T item);
public bool try_send(T item);
public Optional<T> recv();
public Optional<T> try_recv();
public void close();
public bool is_closed();
public int32 size();
```
