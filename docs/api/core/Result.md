# `Result`

> [!NOTE]
> Package: `solix.core` · Source: `src/core/Result.slx`

## Class `Result<T, E>`

```solix
public class Result<T, E> implements IStringable
```

### Fields

```solix
public T ok_value;
public E error_value;
public bool is_ok_flag;
```

### Public Methods & Constructors

```solix
public Result();
public static Result<T, E> ok(T value);
public static Result<T, E> err(E error);
public bool is_ok();
public bool is_err();
public T unwrap();
public E unwrap_err();
public T unwrap_or(T fallback);
public String to_string();
```
