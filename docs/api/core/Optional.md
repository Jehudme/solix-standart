# `Optional`

> [!NOTE]
> Package: `solix.core` · Source: `src/core/Optional.slx`

## Overview

`Optional<T>` is a single-element container that explicitly represents whether a value is present or absent. It replaces ambiguous `null` return values with a self-documenting type that forces callers to inspect presence, supply a fallback, or unwrap intentionally.

An `Optional<T>` allocates a small wrapper object holding the reference `value_field` and a boolean `has_value_flag`. It does not perform deep copies of the wrapped value, and it is **not** synchronized for concurrent mutation (though the public API itself exposes no mutators after construction).

### When to Use `Optional<T>` vs Alternatives

- Use **`Optional<T>`** for lookups, searches, or configuration reads where "no value" is a normal outcome and no extra error detail is needed.
- Use **[`Result<T, E>`](Result.md)** when failure carries diagnostic information (an error code, message, or exception object).
- Use a plain reference or value directly when presence is guaranteed by contract; avoid storing `Optional<T>` in large tight arrays or performance-critical fields where wrapper allocation overhead matters.

## Declaration

```solix
public class Optional<T> implements IStringable
```

- **Type parameter `T`:** The type of the optionally contained value.
- **Implements:** [`IStringable`](Interfaces.md#istringable)

## Constructors

### `Optional()`

Creates an empty `Optional<T>` with no value (`has_value_flag` is `false`).

### `Optional(T value)`

Creates an `Optional<T>` wrapping `value`. If `value` is `null`, the resulting instance is empty rather than throwing; otherwise it stores `value` and marks itself as present.

## Static Factory Methods

### `Optional::of<T>(T value)`

Returns an `Optional<T>` containing the non-null `value`.

- **Parameters:** `value` — The value to wrap; must not be `null`.
- **Returns:** A present `Optional<T>` holding `value`.
- **Throws:** `NullPointerException` if `value == null`.

### `Optional::empty<T>()`

Returns a new empty `Optional<T>` instance.

- **Returns:** An empty `Optional<T>`.

### `Optional::of_nullable<T>(T value)`

Returns a present `Optional<T>` if `value` is non-null, or an empty `Optional<T>` if `value == null`.

- **Parameters:** `value` — The possibly-null value to wrap.
- **Returns:** A present or empty `Optional<T>`.

> [!TIP]
> Prefer `Optional::of_nullable<T>(val)` at boundaries with APIs that may return `null`, and `Optional::of<T>(val)` when `null` indicates a bug that should fail immediately.

## Inspection & Unwrapping Methods

### `bool is_present()`

Returns `true` if a value is present, or `false` if empty.

### `bool is_empty()`

Returns `true` if no value is present, or `false` if present. Exact inverse of `is_present()`.

### `bool has_value()`

Alias for `is_present()`. Returns `true` if a value is present.

### `T get()`

Returns the wrapped value if present.

- **Returns:** The contained value of type `T`.
- **Throws:** [`NoSuchElementException`](Exceptions.md#nosuchelementexception) if the `Optional<T>` is empty.

### `T value()`

Alias for `get()`. Returns the wrapped value if present.

- **Returns:** The contained value of type `T`.
- **Throws:** [`NoSuchElementException`](Exceptions.md#nosuchelementexception) if the `Optional<T>` is empty.

## Fallback & Functional Methods

### `T or_else(T fallback)`

Returns the contained value if present; otherwise returns `fallback`. Note that `fallback` is always evaluated by the caller before `or_else` runs—use `or_else_get` if computing the default is expensive.

- **Parameters:** `fallback` — Default value returned when empty (may be `null`).
- **Returns:** The contained value, or `fallback`.

### `T or_else_get(T(*)() supplier)`

Returns the contained value if present; otherwise invokes the zero-argument `supplier` callback and returns its result.

- **Parameters:** `supplier` — Function pointer returning a fallback `T`. Only checked for `null` and invoked when this `Optional<T>` is empty.
- **Returns:** The contained value, or the result of `supplier()`.
- **Throws:** [`ArgumentNullException`](Exceptions.md#argumentnullexception) if this `Optional<T>` is empty and `supplier == null`.

### `void if_present(void(*)(T) consumer)`

If a value is present, invokes `consumer` with the contained value; does nothing if empty.

- **Parameters:** `consumer` — Function pointer receiving `T`. Only checked for `null` when a value is present.
- **Throws:** [`ArgumentNullException`](Exceptions.md#argumentnullexception) if a value is present and `consumer == null`.

### `Optional<T> filter(bool(*)(T) predicate)`

Tests the contained value against `predicate` if present. Returns `this` if the value satisfies `predicate`; otherwise returns a new empty `Optional<T>`.

- **Parameters:** `predicate` — Function pointer returning `true` to keep the value or `false` to discard it. Only checked for `null` when a value is present.
- **Returns:** `this` if present and matching; otherwise a new empty `Optional<T>`.
- **Throws:** [`ArgumentNullException`](Exceptions.md#argumentnullexception) if a value is present and `predicate == null`.

> [!WARNING]
> Because `or_else_get`, `if_present`, and `filter` only validate their callback argument on the branch where it is actually needed, passing a `null` callback will silently succeed when it isn't executed and throw `ArgumentNullException` when it is. Also note that `Optional::of(null)` throws `NullPointerException` (a runtime exception not declared in `Exceptions.slx`).

## Formatting

### `String to_string()`

Returns `"Optional::empty"` when empty, or `"Optional[" + this.value_field + "]"` when present.

> [!NOTE]
> `Optional<T>` does not implement `IEquatable<T>`, `IHashable`, or `ICloneable<T>`. Comparing two `Optional<T>` instances with `==` checks reference identity rather than wrapped value equality.

## Example

```solix
import solix.core.Optional;
import solix.core.String;

public class OptionalDemo {
    private static String default_name() {
        return new String("guest");
    }

    private static bool is_non_empty(String s) {
        return !s.is_blank();
    }

    public static void main() {
        Optional<String> empty_opt = Optional::of_nullable<String>(null);
        String resolved = empty_opt.or_else_get(OptionalDemo::default_name);

        Optional<String> user_opt = Optional::of<String>(new String("Ada"));
        Optional<String> valid_opt = user_opt.filter(OptionalDemo::is_non_empty);

        if (valid_opt.is_present()) {
            String message = String::format("Hello, {} (fallback={})", valid_opt.get(), resolved);
            // "Hello, Ada (fallback=guest)"
        }
    }
}
```
