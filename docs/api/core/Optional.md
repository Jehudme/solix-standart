# `Optional`

> [!NOTE]
> Package: `solix.core` · Source: `src/core/Optional.slx`

## Class `Optional<T>`

```solix
public class Optional<T> implements IStringable
```

### Public Methods & Constructors

```solix
public Optional();
public Optional(T value);
public static Optional<T> of(T value);
public static Optional<T> empty();
public static Optional<T> of_nullable(T value);
public bool is_present();
public bool is_empty();
public bool has_value();
public T get();
public T value();
public T or_else(T fallback);
public T or_else_get(T(*)() supplier);
public void if_present(void(*)(T) consumer);
public Optional<T> filter(bool(*)(T) predicate);
public String to_string();
```
