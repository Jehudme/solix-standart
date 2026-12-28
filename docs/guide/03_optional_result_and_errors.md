# 03. Optional, Result & Exceptions

> [!TIP]
> Use `Optional<T>` when a value may be absent, `Result<T, E>` when an operation can fail with a recoverable error value, and typed exceptions when unwinding is the right contract.

## 1. Avoiding Null Bugs with `Optional<T>`

```solix
package guide.optional_result;

import solix.core.Optional;
import solix.core.Result;
import solix.io.Console;

public class Main {
    public static Optional<string> find_nickname(int32 user_id) {
        if (user_id == 1) {
            return Optional::of<string>("Ada");
        }
        return Optional::empty<string>();
    }

    public static Result<int32, string> parse_positive(int32 raw_val) {
        if (raw_val <= 0) {
            return Result::err<int32, string>("must be positive");
        }
        return Result::ok<int32, string>(raw_val);
    }

    public static int32 main() {
        Optional<string> found = Main::find_nickname(2);
        Console::println("nick=" + found.or_else("guest"));

        Result<int32, string> parsed = Main::parse_positive(-5);
        if (parsed.is_err()) {
            Console::println("error=" + parsed.unwrap_err());
        }
        return 0;
    }
}
```

**Expected Output:**
```text
nick=guest
error=must be positive
```

## 2. Standard Exceptions

`solix.core` adds descriptive validation exceptions on top of the compiler prelude's `Exception` hierarchy:
- `IllegalArgumentException` — invalid parameter value
- `ArgumentNullException` — unexpected `null` argument
- `ArgumentOutOfRangeException` — value outside allowed bounds

> [!WARNING]
> Calling `Optional::get()` on an empty `Optional` or `Result::unwrap()` on an error `Result` traps/throws at runtime. Always check `is_present()` / `is_ok()`, or use `or_else(...)` / `unwrap_or(...)`.

See the full [Core API Reference](../api/core/README.md) (`Optional`, `Result`, `Exceptions`).
