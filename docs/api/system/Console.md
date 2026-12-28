# `Console`

> [!NOTE]
> Package: `solix.system` · Source: `src/system/Console.slx`

## Overview

`solix.system.Console` is a compatibility re-export alias pointing directly to [`solix.io.Console`](../io/Console.md). It declares no additional methods, fields, or classes of its own.

- **Blocking vs. non-blocking:** Same as `solix.io.Console` (synchronous stdout/stderr writes and blocking stdin reads).
- **Thread safety:** Same as `solix.io.Console`.
- **Lifecycle / cleanup:** Static class; no handles to close.

## Declaration

```solix
alias Console = solix::io::Console;
```

See [`solix.io.Console`](../io/Console.md) for the complete reference of `print`, `println`, `printf`, diagnostic helpers (`error`, `warning`, `info`, `success`), input readers (`read_line`, `read_char`, `input_int`, `input_double`, `input_bool`), and terminal control methods (`clear`, `flush`, `set_color`, `reset_color`, `set_cursor_position`, `set_title`).

> [!TIP]
> Prefer importing `solix.io.Console` directly in new code, as `solix.system.Console` is purely an alias to it.

## Example

```solix
import solix.system.Console;

Console::println("Hello from solix.system.Console alias!");
```
