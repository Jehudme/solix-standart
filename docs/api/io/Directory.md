# `Directory`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/Directory.slx`

## Overview

`Directory` is a static utility class for querying, creating, deleting, listing, and changing the process working directory. Every operation delegates immediately to native OS bindings; there are no persistent directory handles or streams to close.

### Path Handling & Error Semantics

- Null paths throw `ArgumentNullException("directory_path", "Directory path cannot be null")` on every method **except** `exists()`, which returns `false`.
- `delete*`, `list_files`, and `list_directories` explicitly check `Directory::exists(...)` first and throw `DirectoryNotFoundException` if the target directory is absent.
- Native failures in `create_directory`, `delete*`, and `set_current_directory` throw `IOException`.

> [!NOTE]
> Unlike [`File`](File.md), `Directory` does **not** resolve virtual `mount://` paths. Pass host filesystem paths only.

> [!WARNING]
> `list_files` and `list_directories` split the native newline-delimited string using `String.lines()` (which splits strictly on `'\n'` without stripping `'\r'`) and discard empty lines.

---

## Class `Directory`

```solix
public class Directory
```

---

## Static Methods

### `exists(string directory_path)`
### `exists(String directory_path)`

```solix
public static bool exists(string directory_path)
public static bool exists(String directory_path)
```

Reports whether `directory_path` exists on disk as a directory.

- **Returns:** `true` if the directory exists; `false` if it does not exist or if `directory_path` is `null` (or `data == null`).

### `create_directory(string directory_path)`
### `create_directory(String directory_path)`

```solix
public static void create_directory(string directory_path)
public static void create_directory(String directory_path)
```

Creates the directory at `directory_path` via `native_create`.

- **Throws:**
  - `ArgumentNullException` if `directory_path` is `null` (or `data == null`).
  - `IOException` if `native_create` returns `false`.

### `delete(string directory_path)`
### `delete(String directory_path)`

```solix
public static void delete(string directory_path)
public static void delete(String directory_path)
```

Deletes an empty directory (`delete_with_recursive(directory_path, false)`).

- **Throws:**
  - `ArgumentNullException` if `directory_path` is `null` (or `data == null`).
  - `DirectoryNotFoundException` if the directory does not exist.
  - `IOException` if deletion fails (for example, when non-empty or lacking permissions).

### `delete_with_recursive(String directory_path, bool recursive)`

```solix
public static void delete_with_recursive(String directory_path, bool recursive)
```

Deletes `directory_path`, optionally removing contents recursively when `recursive` is `true`.

- **Parameters:**
  - `directory_path` — Target directory (`String` overload only; no `string` overload is declared).
  - `recursive` — Pass `true` to remove non-empty directory trees.
- **Throws:**
  - `ArgumentNullException` if `directory_path` is `null` (or `data == null`).
  - `DirectoryNotFoundException` if the directory does not exist.
  - `IOException` if `native_delete` returns `false`.

> [!WARNING]
> Because `delete_with_recursive` only has a `String` parameter overload, wrap string literals with `new String("...")`.

### `list_files(string directory_path)`
### `list_files(String directory_path)`

```solix
public static List<String> list_files(string directory_path)
public static List<String> list_files(String directory_path)
```

Returns file entries inside `directory_path` (queries native mode `1`).

- **Returns:** `List<String>` containing non-empty entry lines returned by `native_list_entries`. Returns an empty list if none are present.
- **Throws:**
  - `ArgumentNullException` if `directory_path` is `null` (or `data == null`).
  - `DirectoryNotFoundException` if the directory does not exist.

### `list_directories(string directory_path)`
### `list_directories(String directory_path)`

```solix
public static List<String> list_directories(string directory_path)
public static List<String> list_directories(String directory_path)
```

Returns subdirectory entries inside `directory_path` (queries native mode `2`).

- **Returns:** `List<String>` containing non-empty entry lines. Empty list if none exist.
- **Throws:**
  - `ArgumentNullException` if `directory_path` is `null` (or `data == null`).
  - `DirectoryNotFoundException` if the directory does not exist.

### `get_current_directory()`

```solix
public static String get_current_directory()
```

Returns the current working directory of the process as a `String`.

### `set_current_directory(string directory_path)`
### `set_current_directory(String directory_path)`

```solix
public static void set_current_directory(string directory_path)
public static void set_current_directory(String directory_path)
```

Changes the process current working directory to `directory_path`.

- **Throws:**
  - `ArgumentNullException` if `directory_path` is `null` (or `data == null`).
  - `IOException` if `native_set_current` returns `false`.

---

## Usage Example

```solix
import solix.io.Directory;
import solix.io.Console;
import solix.collections.List;
import solix.core.String;

String workdir = new String("tmp_build");
if (!Directory::exists(workdir)) {
    Directory::create_directory(workdir);
}

List<String> files = Directory::list_files(workdir);
Console::printf("Files in {}: {}\n", workdir, files.size());

Directory::delete_with_recursive(workdir, true);
```
