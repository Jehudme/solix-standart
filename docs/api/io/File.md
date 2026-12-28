# `File`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/File.slx`

## Overview

`File` is a static utility class for one-shot whole-file operations: existence checks, reading/writing/appending text, reading raw bytes, splitting lines, copying, moving, deleting, and reading basic metadata (`get_size`, `get_last_modified_time`).

### Resource Lifecycle & Buffering

Each method completes its operation within a single native call and does **not** expose open file handles—there is nothing for the caller to close. Because `read_all_text`, `read_all_bytes`, and `read_all_lines` load the **entire file into memory** at once, prefer [`FileStream`](FileStream.md) combined with [`BufferedReader`](BufferedReader.md), [`StreamReader`](StreamReader.md), or [`StreamWriter`](StreamWriter.md) for large files or incremental I/O.

### Virtual `mount://` Paths & `.slxpac` Containers

`File` lazily caches `Environment::is_container_slxpac()` on first `mount://` resolution:

- Paths **not** starting with `"mount://"` pass through unchanged.
- Inside a `.slxpac` container:
  - Read operations (`is_write_operation == false`) strip `"mount://"` and resolve via [`Resource::get_path`](Resource.md#get_pathstring-relative_path).
  - Write operations (`is_write_operation == true`) throw `IOException` with error code `[E0330]` because `.slxpac` archives are read-only.
- Outside a `.slxpac` container:
  - `"mount://<rel>"` resolves to `"./resources/<rel>"` for both reads and writes.

> [!WARNING]
> In `File::move(src, dst)`, **both** `src` and `dst` are resolved with `is_write_operation = true`. Moving a file *out of* `mount://` inside an `.slxpac` archive throws `IOException` `[E0330]`. Use `File::copy(src, dst)` to copy out of a read-only `mount://` path.

> [!NOTE]
> `read_all_lines` delegates to `String::lines()`, which splits only on `'\n'` and does **not** strip trailing `'\r'` characters from CRLF files. For CRLF-aware line reading, use [`BufferedReader.read_line`](BufferedReader.md#read_line) or [`StreamReader.read_line`](StreamReader.md#read_line).

---

## Class `File`

```solix
public class File
```

---

## Virtual Mount Path Helpers

### `is_mount_path(String file_path)`

```solix
public static bool is_mount_path(String file_path)
```

Returns `true` if `file_path != null` and `file_path.starts_with("mount://")`.

### `resolve_mount_path(String file_path, bool is_write_operation)`

```solix
public static String resolve_mount_path(String file_path, bool is_write_operation)
```

Resolves a `mount://` virtual path to a concrete filesystem/resource path.

- **Parameters:**
  - `file_path` — Candidate path. Returned unchanged if not a `mount://` path.
  - `is_write_operation` — Set `true` for mutating operations (write, append, delete, copy destination, move source/destination).
- **Returns:** Resolved path string (`Resource::get_path(rel)` in `.slxpac`, or `"./resources/" + rel` otherwise).
- **Throws:** `IOException` (`[E0330]`) if `is_write_operation` is `true` while running inside an `.slxpac` container.

---

## Existence & Reading

### `exists(string file_path)`
### `exists(String file_path)`
### `exists(String file_path, bool is_resource)`

```solix
public static bool exists(string file_path)
public static bool exists(String file_path)
public static bool exists(String file_path, bool is_resource)
```

Checks whether a file exists.

- Returns `false` if `file_path` is `null` (or `data == null`).
- When `is_resource` is `true`, delegates to [`Resource::exists`](Resource.md#existsstring-relative_path).
- Otherwise resolves `mount://` in read mode and calls `native_exists`.

### `read_all_text(string file_path)`
### `read_all_text(String file_path)`
### `read_all_text(String file_path, bool is_resource)`

```solix
public static String read_all_text(string file_path)
public static String read_all_text(String file_path)
public static String read_all_text(String file_path, bool is_resource)
```

Reads the entire file contents as text into a `String`.

- When `is_resource` is `true`, delegates to [`Resource::read_all_text`](Resource.md#read_all_textstring-relative_path).
- **Throws:**
  - `ArgumentNullException` if `file_path` is `null` (or `data == null`).
  - `FileNotFoundException` if the resolved file does not exist.

### `read_all_bytes(string file_path)`
### `read_all_bytes(String file_path)`

```solix
public static int8[] read_all_bytes(string file_path)
public static int8[] read_all_bytes(String file_path)
```

Reads the entire file as raw binary bytes (`int8[]`).

- **Returns:** Newly allocated `int8[]` containing the file's raw bytes.
- **Throws:**
  - `ArgumentNullException` if `file_path` is `null` (or `data == null`).
  - `FileNotFoundException` if the resolved file does not exist.

### `read_all_lines(string file_path)`
### `read_all_lines(String file_path)`
### `read_all_lines(String file_path, bool is_resource)`

```solix
public static List<String> read_all_lines(string file_path)
public static List<String> read_all_lines(String file_path)
public static List<String> read_all_lines(String file_path, bool is_resource)
```

Reads the entire file as text and splits it into a `List<String>` via `String::lines()`.

- When `is_resource` is `true`, delegates to [`Resource::read_all_lines`](Resource.md#read_all_linesstring-relative_path).
- **Throws:** Same as `read_all_text`.

---

## Writing & Appending

### `write_all_text(string file_path, string file_contents)`
### `write_all_text(String file_path, String file_contents)`

```solix
public static void write_all_text(string file_path, string file_contents)
public static void write_all_text(String file_path, String file_contents)
```

Creates or overwrites the target file with `file_contents`.

- **Parameters:**
  - `file_path` — Destination path (`mount://` resolved in write mode).
  - `file_contents` — Text to write. If `null` (or `data == null`), writes an empty string (`""`).
- **Throws:**
  - `ArgumentNullException` if `file_path` is `null` (or `data == null`).
  - `IOException` if `[E0330]` (read-only `.slxpac`) or `native_write_all_text` returns `false`.

### `append_all_text(string file_path, string file_contents)`
### `append_all_text(String file_path, String file_contents)`

```solix
public static void append_all_text(string file_path, string file_contents)
public static void append_all_text(String file_path, String file_contents)
```

Appends `file_contents` to the target file. Null `file_contents` appends an empty string (`""`).

- **Throws:**
  - `ArgumentNullException` if `file_path` is `null` (or `data == null`).
  - `IOException` if `[E0330]` or `native_append_all_text` returns `false`.

---

## File Management & Metadata

### `delete(string file_path)`
### `delete(String file_path)`

```solix
public static void delete(string file_path)
public static void delete(String file_path)
```

Deletes the file at `file_path`.

- **Null behavior:** Unlike every other mutating method in `File`, `delete` **silently returns** when `file_path` is `null` (or `data == null`) rather than throwing `ArgumentNullException`.
- **Throws:**
  - `IOException` if `[E0330]` (read-only `.slxpac`) or `native_delete` returns `false`.
  - `FileNotFoundException` if the resolved file does not exist.

### `copy(string source_path, string destination_path)`
### `copy(String source_path, String destination_path)`

```solix
public static void copy(string source_path, string destination_path)
public static void copy(String source_path, String destination_path)
```

Copies a file from `source_path` (resolved as read) to `destination_path` (resolved as write).

- **Throws:**
  - `ArgumentNullException` (reported with parameter name `"source_path"`) if either path is `null` (or `data == null`).
  - `FileNotFoundException` if the resolved source file does not exist.
  - `IOException` if destination is a read-only `mount://` path (`[E0330]`) or `native_copy` returns `false`.

### `move(string source_path, string destination_path)`
### `move(String source_path, String destination_path)`

```solix
public static void move(string source_path, string destination_path)
public static void move(String source_path, String destination_path)
```

Moves or renames a file from `source_path` to `destination_path`. **Both** paths are resolved with `is_write_operation = true`.

- **Throws:**
  - `ArgumentNullException` (reported with parameter name `"source_path"`) if either path is `null` (or `data == null`).
  - `FileNotFoundException` if the resolved source file does not exist.
  - `IOException` if either path is a read-only `mount://` path (`[E0330]`) or `native_move` returns `false`.

### `get_size(string file_path)`
### `get_size(String file_path)`

```solix
public static int64 get_size(string file_path)
public static int64 get_size(String file_path)
```

Returns the file size in bytes (`int64`). Resolves `mount://` in read mode.

- **Throws:**
  - `ArgumentNullException` if `file_path` is `null` (or `data == null`).
  - `FileNotFoundException` if the resolved file does not exist.

### `get_last_modified_time(string file_path)`
### `get_last_modified_time(String file_path)`

```solix
public static int64 get_last_modified_time(string file_path)
public static int64 get_last_modified_time(String file_path)
```

Returns the file's last-modified timestamp (`int64`) from `native_get_last_modified`. Resolves `mount://` in read mode.

- **Throws:**
  - `ArgumentNullException` if `file_path` is `null` (or `data == null`).
  - `FileNotFoundException` if the resolved file does not exist.

---

## Usage Example

```solix
import solix.io.File;
import solix.io.Console;
import solix.core.String;

File::write_all_text("greeting.txt", "hello world");
if (File::exists("greeting.txt")) {
    int64 bytes = File::get_size("greeting.txt");
    String text = File::read_all_text("greeting.txt");
    Console::printf("{} ({} bytes)\n", text, bytes);
    File::delete("greeting.txt");
}

// Read-only asset lookup (works both on disk and inside .slxpac)
if (File::exists("mount://config/defaults.json")) {
    String defaults = File::read_all_text("mount://config/defaults.json");
    Console::println(defaults);
}
```
