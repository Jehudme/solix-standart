# `ProcessResult`

> [!NOTE]
> Package: `solix.system` · Source: `src/system/ProcessResult.slx`

## Overview

`ProcessResult` holds the exit code and captured `stdout`/`stderr` produced by [`Process::execute()`](Process.md) or [`Process::run(...)`](Process.md). It implements `solix.core.IStringable` so it can be passed directly to string/console helpers.

- **Blocking vs. non-blocking:** Pure in-memory data class.
- **Thread safety:** Plain mutable fields; safe to read concurrently after creation if not modified.
- **Lifecycle / cleanup:** Managed by ARC; no resources to close.

> [!NOTE]
> `to_string()` returns `this.standard_output` directly (it does **not** include `exit_code` or `standard_error`).

## Class `ProcessResult`

```solix
public class ProcessResult implements IStringable
```

### Fields

#### `exit_code`

```solix
public int32 exit_code
```

Exit status returned by the child process (`0` typically indicates success; `-1` indicates spawn or wait failure).

#### `standard_output`

```solix
public String standard_output
```

Captured stdout decoded as UTF-8. Guaranteed non-null when constructed through `ProcessResult` constructors (defaults to `""`).

#### `standard_error`

```solix
public String standard_error
```

Captured stderr decoded as UTF-8. Guaranteed non-null when constructed through `ProcessResult` constructors (defaults to `""`).

### Public Constructors

#### `ProcessResult()`

```solix
public ProcessResult()
```

Creates an empty successful result with `exit_code = 0`, `standard_output = ""`, and `standard_error = ""`.

#### `ProcessResult(int32, String, String)`

```solix
public ProcessResult(int32 exit_code, String standard_output, String standard_error)
```

Creates a `ProcessResult` with the given status and output strings, normalizing `null` strings to `""`.

- **Parameters:**
  - `exit_code` — Process exit code.
  - `standard_output` — Captured stdout (defaults to `""` if `null`).
  - `standard_error` — Captured stderr (defaults to `""` if `null`).

### Public Methods

#### `success`

```solix
public bool success()
```

Checks whether the child exited with status `0`.

- **Returns:** `true` if `this.exit_code == 0`; `false` otherwise.

#### `to_string`

```solix
public String to_string()
```

Implements `IStringable`. Returns `this.standard_output`.

## Example

```solix
import solix.core.String;
import solix.io.Console;
import solix.system.Process;
import solix.system.ProcessResult;

ProcessResult res = Process::run("true");
if (res.success()) {
    Console::println(res); // prints res.standard_output
}
```
