# `Resource`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/Resource.slx`

## Overview

`Resource` is a static, **read-only** API for locating and reading bundled application assets relative to the runtime's resource root (either an extracted/mounted directory on disk or an `.slxpac` package archive).

### Virtual Prefix & Lifecycle

- Every path-accepting method strips a leading `"mount://"` prefix (8 characters) if present via `strip_mount_prefix`, so callers can pass either `"assets/logo.txt"` or `"mount://assets/logo.txt"`.
- `Resource` exposes no open handles and no write or delete operations; `read_all_text` loads the full resource text in a single native call.

> [!NOTE]
> `read_all_lines` splits text using `String::lines()`, which splits only on `'\n'` and preserves `'\r'` in CRLF files.

> [!TIP]
> Prefer [`File`](File.md) with `"mount://..."` paths when code needs to share a single API between host files and bundled assets; use `Resource` directly when you strictly want read-only access relative to the application resource root.

---

## Class `Resource`

```solix
public class Resource
```

---

## Static Methods

### `get_resource_directory()`

```solix
public static String get_resource_directory()
```

Returns the runtime resource root path from `native_get_resource_root()`.

### `get_path(string relative_path)`
### `get_path(String relative_path)`

```solix
public static String get_path(string relative_path)
public static String get_path(String relative_path)
```

Resolves a resource-relative path (after stripping any leading `"mount://"`) to its full path.

- **Null behavior:**
  - `get_path(string)` wraps `null` as `""` and passes it to `native_get_path`.
  - `get_path(String)` returns `Resource::get_resource_directory()` if `relative_path` is `null` or `relative_path.data == null`.

### `exists(string relative_path)`
### `exists(String relative_path)`

```solix
public static bool exists(string relative_path)
public static bool exists(String relative_path)
```

Checks whether the resource exists under the resource root (stripping any leading `"mount://"`).

- **Returns:** `true` if the resource exists. Returns `false` if the `String` overload receives `null` or `data == null`. (The `string` overload wraps `null` as `""` before querying.)

### `read_all_text(string relative_path)`
### `read_all_text(String relative_path)`

```solix
public static String read_all_text(string relative_path)
public static String read_all_text(String relative_path)
```

Reads the entire resource as text into a `String`.

- **Throws:**
  - `FileNotFoundException` (`"Resource path is null"`) if the `String` overload receives `null` or `data == null`.
  - `FileNotFoundException` (`"Resource not found"`) if `!Resource::exists(clean_path)`.

### `read_all_lines(string relative_path)`
### `read_all_lines(String relative_path)`

```solix
public static List<String> read_all_lines(string relative_path)
public static List<String> read_all_lines(String relative_path)
```

Calls `read_all_text(relative_path)` and splits the result into a `List<String>` via `String::lines()`.

- **Throws:** Same `FileNotFoundException` conditions as `read_all_text`.

---

## Usage Example

```solix
import solix.io.Resource;
import solix.io.Console;
import solix.collections.List;
import solix.core.String;

if (Resource::exists("mount://strings/en.txt")) {
    List<String> lines = Resource::read_all_lines("strings/en.txt");
    Console::printf("Loaded {} lines from {}\n", lines.size(), Resource::get_resource_directory());
}
```
