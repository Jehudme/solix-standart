# `Result`

> [!NOTE]
> Package: `solix.core` · Source: `src/core/Result.slx`

## Overview

`Result<T, E>` represents the outcome of an operation that can either succeed with a value of type `T` (`Ok`) or fail with an error of type `E` (`Err`). It enables explicit, exception-free error propagation where failure is an expected part of the API contract (such as parsing, validation, or I/O helpers).

`Result<T, E>` is a lightweight wrapper object storing three public fields (`ok_value`, `error_value`, `is_ok_flag`). It allocates one object per returned result and performs no defensive copying or synchronization.

### When to Use `Result<T, E>` vs Alternatives

- Use **`Result<T, E>`** when callers should explicitly inspect and handle errors with structured error data (`E`).
- Use **[`Optional<T>`](Optional.md)** when an operation can simply return "nothing" with no error reason.
- Use exceptions from **[`Exceptions`](Exceptions.md)** for programmer errors (invalid arguments, violated preconditions) or exceptional failures that should unwind multiple stack frames.

## Declaration

```solix
public class Result<T, E> implements IStringable
```

- **Type parameter `T`:** Type of the success payload.
- **Type parameter `E`:** Type of the error payload.
- **Implements:** [`IStringable`](Interfaces.md#istringable)

## Public Fields

| Field | Type | Description |
| :--- | :--- | :--- |
| `ok_value` | `T` | The success value stored when `is_ok_flag` is `true` (default/uninitialized when `Err`). |
| `error_value` | `E` | The error value stored when `is_ok_flag` is `false` (default/uninitialized when `Ok`). |
| `is_ok_flag` | `bool` | State discriminator: `true` for an `Ok` result, `false` for an `Err` result. |

> [!WARNING]
> Because `ok_value`, `error_value`, and `is_ok_flag` are **public and mutable**, external code can overwrite them directly and violate the `Ok`/`Err` invariant. Always prefer the static factories (`Result::ok`, `Result::err`) and accessor methods (`is_ok`, `is_err`, `unwrap`, `unwrap_err`, `unwrap_or`) instead of reading or mutating fields directly.

## Constructor

### `Result()`

Creates a default `Result<T, E>` initialized in the `Err` state (`is_ok_flag = false`) with uninitialized `ok_value` and `error_value`. Prefer `Result::ok` or `Result::err` so the active payload is always explicitly populated.

## Static Factory Methods

### `Result::ok<T, E>(T value)`

Creates a `Result<T, E>` representing success with `value` stored in `ok_value` and `is_ok_flag` set to `true`.

- **Parameters:** `value` — Success payload (may be `null` if `T` is a reference type).
- **Returns:** An `Ok` result wrapping `value`.

### `Result::err<T, E>(E error)`

Creates a `Result<T, E>` representing failure with `error` stored in `error_value` and `is_ok_flag` set to `false`.

- **Parameters:** `error` — Error payload (may be `null` if `E` is a reference type).
- **Returns:** An `Err` result wrapping `error`.

## Inspection & Unwrapping Methods

### `bool is_ok()`

Returns `true` if this result holds an `Ok` value (`is_ok_flag == true`), otherwise `false`.

### `bool is_err()`

Returns `true` if this result holds an `Err` value (`is_ok_flag == false`), otherwise `false`.

### `T unwrap()`

Returns the contained `Ok` value, or throws if this result is `Err`.

- **Returns:** `this.ok_value`.
- **Throws:** [`InvalidOperationException`](Exceptions.md#invalidoperationexception) with message `"Called Result::unwrap() on an Err value: " + this.error_value` if `is_err()`.

### `E unwrap_err()`

Returns the contained `Err` value, or throws if this result is `Ok`.

- **Returns:** `this.error_value`.
- **Throws:** [`InvalidOperationException`](Exceptions.md#invalidoperationexception) with message `"Called Result::unwrap_err() on an Ok value: " + this.ok_value` if `is_ok()`.

### `T unwrap_or(T fallback)`

Returns the contained `Ok` value if `is_ok()`; otherwise returns `fallback` without throwing.

- **Parameters:** `fallback` — Default value returned when this result is `Err`.
- **Returns:** `this.ok_value` when `Ok`, otherwise `fallback`.

## Formatting

### `String to_string()`

Returns `"Result::Ok(" + this.ok_value + ")"` when `is_ok()`, or `"Result::Err(" + this.error_value + ")"` when `is_err()`.

> [!NOTE]
> `Result<T, E>` does not currently implement `IEquatable`, `IHashable`, or `ICloneable`, and it does not include combinators like `map` or `and_then`. Use explicit `if (res.is_ok())` branching for chaining.

## Example

```solix
import solix.core.Result;
import solix.core.String;

public class ResultDemo {
    public static Result<int32, String> divide(int32 a, int32 b) {
        if (b == 0) {
            return Result::err<int32, String>(new String("division by zero"));
        }
        return Result::ok<int32, String>(a / b);
    }

    public static void main() {
        Result<int32, String> ok_res = ResultDemo::divide(10, 2);
        Result<int32, String> err_res = ResultDemo::divide(10, 0);

        int32 value = ok_res.unwrap();          // 5
        int32 safe = err_res.unwrap_or(-1);     // -1

        if (err_res.is_err()) {
            String msg = err_res.unwrap_err();  // "division by zero"
        }
    }
}
```
