# `Path`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/Path.slx`

## Overview

`Path` represents a filesystem or resource path string and provides lexical manipulation (`parent`, `filename`, `extension`, `normalized`, `/` joining, equality) alongside static helper functions. It implements `IStringable` and `IEquatable<Path>`.

### Purely Lexical Operations

`Path` holds only a `String` (`raw_value`) and delegates parsing/joining/normalization to native path-string helpers. It **never** touches the filesystem, checks whether a file exists, resolves symlinks, or opens any OS handle—so it has no close semantics or destructor.

### Virtual Path Schemes

`Path` includes `is_resource()` / `is_resource_path()` and `to_resource_path()` helpers for the `"res://"` scheme.

> [!NOTE]
> `Path::is_resource_path` checks specifically for the **`"res://"`** prefix—it returns `false` for **`"mount://"`** paths. To test for `mount://` virtual paths used by [`File`](File.md) and [`Resource`](Resource.md), use [`File.is_mount_path`](File.md#is_mount_pathstring-file_path).

---

## Class `Path`

```solix
public class Path implements IStringable, IEquatable<Path>
```

### Static Fields

#### `DIRECTORY_SEPARATOR`

```solix
public static char DIRECTORY_SEPARATOR = Path::native_get_separator();
```

Host platform directory separator character (e.g., `'/'` on POSIX systems, `'\\'` on Windows).

### Constructors

All constructors coerce `null` inputs to an empty `String("")`.

| Constructor | Behavior |
| :--- | :--- |
| `public Path()` | Creates an empty path (`""`). |
| `public Path(string path_string)` | Wraps `path_string`, or `""` if `null`. |
| `public Path(String path_object)` | Stores `path_object` directly, or `""` if `null`. |
| `public Path(char[] characters)` | Constructs a `String` from `characters`, or `""` if `null`. |

---

## Instance Methods

### `value()` and `to_string()`

```solix
public String value()
public String to_string()
```

Both return the underlying `String` (`raw_value`). `to_string()` satisfies `IStringable`.

### `is_empty()`

```solix
public bool is_empty()
```

Returns `true` if `raw_value.is_empty()` is `true`.

### `parent()`

```solix
public Path parent()
```

Returns `new Path(Path::get_directory_name(this.raw_value))`.

### `filename()`

```solix
public Path filename()
```

Returns `new Path(Path::get_file_name(this.raw_value))`.

### `extension()`

```solix
public String extension()
```

Returns `Path::get_extension(this.raw_value)`.

### `filename_without_extension()`

```solix
public String filename_without_extension()
```

Returns `Path::get_file_name_without_extension(this.raw_value)`.

### `is_absolute_path()`

```solix
public bool is_absolute_path()
```

Returns `Path::is_absolute(this.raw_value)`.

### `is_resource()`

```solix
public bool is_resource()
```

Returns `Path::is_resource_path(this.raw_value)` (`true` if starting with `"res://"`).

### `normalized()`

```solix
public Path normalized()
```

Returns `new Path(Path::normalize(this.raw_value))`.

### `equals(Path other_path)`

```solix
public bool equals(Path other_path)
```

Delegates to `this == other_path`. Satisfies `IEquatable<Path>`.

---

## Operators

### Path Joining (`operator/`)

```solix
public Path operator/(Path other_path)
public Path operator/(String other_string)
public Path operator/(string other_str)
```

Combines `this` with the right-hand segment using `Path::combine(...)` and returns a new `Path`. If the right-hand operand is `null`, returns `this` unchanged.

### Equality (`operator==`, `operator!=`)

```solix
public bool operator==(Path other_path)
public bool operator!=(Path other_path)
```

Compares `raw_value` lexically via `String.equals(...)`. Safe with `null`: `p == null` returns `false` and `p != null` returns `true` (when `p` is non-null).

> [!TIP]
> Because `operator==` performs raw string equality without normalizing first, compare `a.normalized() == b.normalized()` when paths may contain redundant separators or `.` / `..` segments.

---

## Static Methods

### `join<args...>(args...)`

```solix
public static Path join<args...>(args...)
```

Variadically joins any number of path segments by converting each argument with `String::from_any(...)` and folding with `operator/`.

- **Returns:** Combined `Path`, or `new Path("")` if zero arguments are passed.

### `combine(String first_path, String second_path)`
### `combine(string first_path, string second_path)`

```solix
public static String combine(String first_path, String second_path)
public static String combine(string first_path, string second_path)
```

Joins two path segments via `native_combine`. Null inputs (or `data == null`) are coerced to `""`.

### `get_directory_name(String target_path)`

```solix
public static String get_directory_name(String target_path)
```

Returns the parent directory portion of `target_path`, or `""` if `target_path` is `null` or `data == null`.

### `get_file_name(String target_path)`

```solix
public static String get_file_name(String target_path)
```

Returns the final path component (file name and extension), or `""` if `null`.

### `get_extension(String target_path)`

```solix
public static String get_extension(String target_path)
```

Returns the file extension of `target_path`, or `""` if `null`.

### `get_file_name_without_extension(String target_path)`

```solix
public static String get_file_name_without_extension(String target_path)
```

Returns the file name with its extension removed, or `""` if `null`.

### `is_absolute(String target_path)`

```solix
public static bool is_absolute(String target_path)
```

Reports whether `target_path` is an absolute path on the host platform. Returns `false` if `null`.

### `get_temp_path()`

```solix
public static String get_temp_path()
```

Returns the host system temporary directory path via `native_get_temp_path()`.

### `is_resource_path(String target_path)`

```solix
public static bool is_resource_path(String target_path)
```

Returns `true` if `target_path` is non-null and starts with `"res://"`. Returns `false` otherwise.

### `to_resource_path(String relative_path)`

```solix
public static String to_resource_path(String relative_path)
```

Prepends `"res://"` if not already present. Returns `"res://"` if `relative_path` is `null` or `data == null`; returns `relative_path` unchanged if it already starts with `"res://"`.

---

## Usage Example

```solix
import solix.io.Path;
import solix.io.Console;

Path config = Path::join("etc", "solix", "app.json");
Path sibling = config.parent() / "overrides.json";

Console::println(config.filename_without_extension()); // "app"
Console::println(config.extension());
Console::println(sibling.normalized());
```
