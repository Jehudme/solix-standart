# `OnceLock`

> [!NOTE]
> Package: `solix.sync` · Source: `src/sync/OnceLock.slx`

## Class `OnceLock<T>`

```solix
public class OnceLock<T>
```

### Public Methods & Constructors

```solix
public OnceLock();
public T get_or_init(T(*)() init_fn);
public Optional<T> get();
public bool set(T val);
public bool is_initialized();
```
