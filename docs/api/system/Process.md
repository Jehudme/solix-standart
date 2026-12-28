# `Process`

> [!NOTE]
> Package: `solix.system` · Source: `src/system/Process.slx`

## Overview

`Process` spawns and manages external OS child processes with piped `stdout` and `stderr`, inheriting the host environment plus any virtual overrides set via [`Environment::set_env`](Environment.md). Active child handles are stored in a poison-safe global native table keyed by `int64 process_handle`.

- **Blocking vs. non-blocking:**
  - `start()` spawns the child process and returns immediately (or sets `process_handle = -1` if spawning fails).
  - `wait_for_exit()` blocks until the child terminates and collects both `stdout` and `stderr` via Rust's `Child::wait_with_output()` (draining both pipes concurrently to avoid OS pipe buffer deadlocks).
  - `execute()` and static `Process::run(...)` block until completion and return a [`ProcessResult`](ProcessResult.md).
  - `kill()` sends a termination signal and blocks briefly in `child.wait()` to reap the zombie process.
- **Thread safety:** The global native process table is mutex-protected, though an individual `Process` instance's fields (`started_flag`, `exited_flag`, `argument_list`) are not synchronized—avoid mutating the same `Process` object concurrently from multiple threads.
- **Lifecycle / cleanup:** The destructor `~Process()` automatically calls `kill()` if `started_flag && !exited_flag`. Calling `wait_for_exit()` or `execute()` automatically calls `start()` if not yet started. `start()` is a no-op if already started.
- **Output buffering caveat:** `get_stdout()` and `get_stderr()` return cached output populated **only** when `wait_for_exit()` completes. Calling them before `wait_for_exit()` returns `""`. Calling `kill()` removes the process entry from the native table, so `get_stdout()`/`get_stderr()` also return `""` after `kill()`.
- **Error / spawn failure behavior:** `start()` does **not** throw if the executable does not exist or fails to spawn; instead, `process_handle` is `-1L`, `wait_for_exit()` returns `-1`, and `get_stdout()`/`get_stderr()` return `""`.
- **Argument encoding edge case:** `start()` joins arguments with `'\0'`. In the native bridge, if the joined string contains `'\0'` it splits on `'\0'`; otherwise it falls back to splitting on `'\t'`. A **single** argument containing a literal tab character (`\t`) will therefore be split into multiple arguments.

> [!WARNING]
> Do not call `get_stdout()` or `get_stderr()` while the child is still running expecting streaming output—they return `""` until `wait_for_exit()` finishes.

> [!NOTE]
> `Process` executes the binary directly via `std::process::Command::new` (no shell interpretation). Shell operators like `|`, `&&`, or globs require invoking a shell explicitly (e.g., `sh -c ...`).

## Class `Process`

```solix
public class Process
```

### Public Constructors & Destructor

#### `Process(string)` / `Process(String)`

```solix
public Process(string command_text)
public Process(String command_object)
```

Creates a `Process` configured to run the specified executable with an empty argument list.

- **Parameters:**
  - `command_text` / `command_object` — Executable name or path. Normalized to `""` if `null`.

#### `Process(String, List<String>)` / `Process(string, List<String>)`

```solix
public Process(String command_object, List<String> arguments)
public Process(string command_text, List<String> arguments)
```

Creates a `Process` with the specified executable and initial argument list.

- **Parameters:**
  - `command_object` / `command_text` — Executable name or path (defaults to `""` if `null`).
  - `arguments` — Argument list (defaults to a new empty `List<String>` if `null`).

#### `~Process()`

If `started_flag && !exited_flag`, calls `this.kill()` to terminate and reap the still-running child process.

### Public Methods

#### `add_argument` (primitive `string` / boxed `String`)

```solix
public void add_argument(string argument_text)
public void add_argument(String argument_object)
```

Appends a single command-line argument to the process's argument list. Ignored if `null`. Call before `start()`.

- **Parameters:**
  - `argument_text` / `argument_object` — Argument to append.

#### `start`

```solix
public void start()
```

Spawns the child process with piped `stdout`/`stderr` and all virtual environment overrides from [`Environment`](Environment.md). No-op if already started. Does not throw on spawn failure (`process_handle` becomes `-1L`).

#### `wait_for_exit`

```solix
public int32 wait_for_exit()
```

Starts the process if not already started, blocks until it exits, captures `stdout` and `stderr`, and returns the exit code. Subsequent calls return the cached exit code immediately.

- **Returns:** Child exit code (e.g., `0` on success), or `-1` if spawning failed, wait failed, or the process was terminated by a signal without an explicit exit code (native falls back to `0`/`1` when `code()` is `None` depending on `status.success()`).

#### `get_stdout`

```solix
public String get_stdout()
```

Returns the captured standard output decoded lossily as UTF-8.

- **Returns:** Captured `stdout` `String`, or `""` if the process handle is invalid, has not finished `wait_for_exit()`, or was removed by `kill()`.

#### `get_stderr`

```solix
public String get_stderr()
```

Returns the captured standard error decoded lossily as UTF-8.

- **Returns:** Captured `stderr` `String`, or `""` if the process handle is invalid, has not finished `wait_for_exit()`, or was removed by `kill()`.

#### `kill`

```solix
public bool kill()
```

Removes the process from the native table, terminates the child process if still running, waits for it to be reaped, and marks `exited_flag = true`.

- **Returns:** `true` if `child.kill()` succeeded; `false` if the handle was invalid, already exited, or killing failed.

#### `execute`

```solix
public ProcessResult execute()
```

Convenience wrapper that calls `wait_for_exit()`, `get_stdout()`, and `get_stderr()` and packages them into a [`ProcessResult`](ProcessResult.md).

- **Returns:** A `ProcessResult` containing exit code, captured stdout, and captured stderr.

#### `run` (static convenience runners)

```solix
public static ProcessResult run(string command_text)
public static ProcessResult run(String command_object)
public static ProcessResult run(String command_object, List<String> arguments)
```

Creates a `Process`, runs `execute()`, and returns the resulting [`ProcessResult`](ProcessResult.md).

- **Parameters:**
  - `command_text` / `command_object` — Executable name or path.
  - `arguments` — Optional list of command-line arguments.
- **Returns:** A `ProcessResult` containing exit code, captured stdout, and captured stderr.

## Example

```solix
import solix.collections.List;
import solix.core.String;
import solix.system.Process;
import solix.system.ProcessResult;

List<String> args = new List<String>();
args.add(new String("hello"));
args.add(new String("solix"));

ProcessResult res = Process::run(new String("echo"), args);
if (res.success()) {
    String output = res.standard_output;
}
```
