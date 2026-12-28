# `Environment`

> [!NOTE]
> Package: `solix.system` · Source: `src/system/Environment.slx`

## Overview

`Environment` provides static utilities for reading and overriding environment variables, querying OS/platform/CPU/PID metadata, retrieving current and temp directories, inspecting Solix container packaging format (`slxpac`, `slxarc`, `slxb`, `source`), and terminating the current process.

- **Blocking vs. non-blocking:** Synchronous in-process calls (note `os_version()` reads `/etc/os-release` on Linux when available).
- **Thread safety:** The virtual environment override map in the native bridge is guarded by a poison-safe `RwLock<BTreeMap<String, String>>`, making concurrent reads and writes safe.
- **Virtual environment override model (important!):**
  - `set_env` / `set_environment_variable` **do not** mutate the OS environment directly (`std::env::set_var`). Instead, they write to a process-local `VIRTUAL_ENV_OVERRIDES` table (avoiding unsafety in multi-threaded processes).
  - `get_env` / `get_environment_variable` and `get_all_env` check `VIRTUAL_ENV_OVERRIDES` first and fall back to OS `std::env`.
  - [`Process::start`](Process.md) injects all virtual overrides into spawned child processes.
  - Passing `null` or empty key, or a key/value containing `'\0'`, is silently ignored by `set_env`.
- **Known stub caveat:** In `src/system/Environment.slx`, `get_command_line_args()` and `get_args()` currently return an empty `List<String>()` without invoking the native bridge (`env_native_get_args`).
- **Lifecycle / cleanup:** Static class; no resources to release.

> [!WARNING]
> `Environment::get_command_line_args()` and `Environment::get_args()` currently always return an empty `List<String>()` in `src/system/Environment.slx`.

> [!WARNING]
> `Environment::exit_process(int32)` calls `exit(exit_code)` directly, terminating the process immediately without unwinding the call stack or running pending `finally` blocks / destructors.

> [!NOTE]
> `is_slxpac()`, `is_container_slxpac()`, `is_container_slxarc()`, and `get_container_kind()` check VM metrics (`36..=38`) first and fall back to the `SOLIX_CONTAINER_KIND` environment variable when unset (returning `"source"` if none match).

## Class `Environment`

```solix
public class Environment
```

### Public Methods

#### `get_env` / `get_environment_variable`

```solix
public static String get_env(String key_name)
public static String get_env(string key_name)
public static String get_environment_variable(String key_name)
public static String get_environment_variable(string key_name)
```

Retrieves the value of an environment variable, checking virtual overrides before the OS environment. `get_environment_variable` is an alias for `get_env`.

- **Parameters:**
  - `key_name` — Variable name to look up. May be `null`.
- **Returns:** Boxed `String` value, or `null` if `key_name` is `null` or the variable is not set.

#### `has_environment_variable`

```solix
public static bool has_environment_variable(String key_name)
public static bool has_environment_variable(string key_name)
```

Checks whether an environment variable is present (in virtual overrides or the OS environment).

- **Parameters:**
  - `key_name` — Variable name to test. May be `null`.
- **Returns:** `true` if `get_env(key_name) != null`; `false` otherwise.

#### `set_env` / `set_environment_variable`

```solix
public static void set_env(String key_name, String variable_value)
public static void set_env(string key_name, string variable_value)
public static void set_environment_variable(String key_name, String variable_value)
public static void set_environment_variable(string key_name, string variable_value)
```

Sets or updates an entry in the process-local virtual environment override map. `set_environment_variable` is an alias for `set_env`.

- **Parameters:**
  - `key_name` — Variable name. Ignored silently if `null`, empty, or containing `'\0'`.
  - `variable_value` — Value to associate. If `null`, treated as `""`. Ignored silently if containing `'\0'`.

#### `get_all_env`

```solix
public static HashMap<String, String> get_all_env()
```

Returns a merged snapshot of all OS environment variables overlaid with all virtual overrides set via `set_env`.

- **Returns:** `HashMap<String, String>` mapping variable names to values.

#### `get_command_line_args` / `get_args`

```solix
public static List<String> get_command_line_args()
public static List<String> get_args()
```

Currently returns a new empty `List<String>()` (stub in `src/system/Environment.slx`). `get_args` delegates to `get_command_line_args`.

- **Returns:** An empty `List<String>`.

#### `os_name`

```solix
public static String os_name()
```

Returns the Rust target OS name (`std::env::consts::OS`, e.g., `"linux"`, `"windows"`, `"macos"`).

#### `os_version`

```solix
public static String os_version()
```

Returns a human-readable OS version string: reads `PRETTY_NAME` from `/etc/os-release` when present, otherwise falls back to `"<os> (<arch>)"`.

#### `is_windows` / `is_linux` / `is_macos`

```solix
public static bool is_windows()
public static bool is_linux()
public static bool is_macos()
```

Compile-time target OS checks (`cfg!(target_os = ...)`). Return `true` on the matching platform.

#### `processor_count`

```solix
public static int32 processor_count()
```

Returns the number of available logical CPU cores (`std::thread::available_parallelism()`), falling back to `1` if unavailable.

#### `process_id`

```solix
public static int64 process_id()
```

Returns the current OS process ID (`std::process::id()`).

#### `exit_process`

```solix
public static void exit_process(int32 exit_code)
```

Immediately terminates the current process with `exit_code` via the built-in `exit(exit_code)`. Does not return.

- **Parameters:**
  - `exit_code` — Process exit status (`0` typically indicates success).

#### `get_current_directory`

```solix
public static String get_current_directory()
```

Delegates to `solix.io.Directory::get_current_directory()`.

#### `get_temp_directory`

```solix
public static String get_temp_directory()
```

Delegates to `solix.io.Path::get_temp_path()`.

#### `is_slxpac` / `is_container_slxpac`

```solix
public static bool is_slxpac()
public static bool is_container_slxpac()
```

Returns `true` if running inside a `.slxpac` container (VM metric `36 == 1` or `SOLIX_CONTAINER_KIND == "slxpac"`). Both methods call the same native check.

#### `is_container_slxarc`

```solix
public static bool is_container_slxarc()
```

Returns `true` if running inside a `.slxarc` container (VM metric `37 == 1` or `SOLIX_CONTAINER_KIND == "slxarc"`).

#### `get_container_kind`

```solix
public static String get_container_kind()
```

Returns the active container kind string: `"slxpac"`, `"slxarc"`, `"slxb"`, the value of `SOLIX_CONTAINER_KIND` if set, or `"source"` otherwise.

## Example

```solix
import solix.core.String;
import solix.system.Environment;

Environment::set_env("APP_MODE", "staging");
String mode = Environment::get_env("APP_MODE"); // "staging"
int32 cores = Environment::processor_count();
String os = Environment::os_name();
String kind = Environment::get_container_kind();
```
