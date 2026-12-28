# `FileStream`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/FileStream.slx`

## Overview

`FileStream` implements [`IStream`](IStream.md) over an OS file handle (`int64 os_handle`). It provides direct, unbuffered (at the Solix layer) binary byte I/O, seeking, flushing, and length/position queries.

### Raw Bytes vs. Text

`FileStream` reads and writes **raw bytes** (`int8[]` or unsigned `0..255` via `read_byte`/`write_byte`) with no character encoding or newline conversion. To read or write UTF-8 text and lines, wrap a `FileStream` with [`StreamReader`](StreamReader.md) (or [`BufferedReader`](BufferedReader.md)) and [`StreamWriter`](StreamWriter.md).

### Buffering & Performance

`FileStream` does **not** maintain a managed buffer in Solix code; every `read`, `write`, `read_byte`, `write_byte`, `seek`, `length`, and `position` call invokes a native runtime function directly. For byte-by-byte or line-by-line reading, wrap it in [`BufferedReader`](BufferedReader.md) or [`StreamReader`](StreamReader.md) to avoid a native call per byte.

### Resource Lifecycle & RAII Semantics

- Opening acquires an OS handle via `native_open(path_chars, (int32)mode)`.
- `~FileStream()` (destructor) automatically calls `this.close()`, ensuring handles are eventually released even if an exception unwinds scope.
- `close()` calls `native_close(this.os_handle)`, sets `closed_flag = true`, and resets `os_handle = -1L`. Calling `close()` more than once is a safe no-op.
- **`close()` does not call `flush()` first** in `FileStream.slx` (unlike [`StreamWriter.close()`](StreamWriter.md#close)). Call `flush()` explicitly before `close()` when durability before close matters.

> [!WARNING]
> Always call `flush()` (for writes) and `close()` explicitly when you finish with a `FileStream` rather than relying solely on the destructor, so OS descriptors are released deterministically and write errors are not deferred.

> [!NOTE]
> Unlike [`File`](File.md), `FileStream` passes the path straight to `native_open` and does **not** resolve virtual `mount://` paths. Use [`File.resolve_mount_path`](File.md#resolve_mount_pathstring-file_path-bool-is_write_operation) or [`Resource.get_path`](Resource.md#get_pathstring-relative_path) first if needed.

---

## Class `FileStream`

```solix
public class FileStream implements IStream
```

### Constructors

#### `FileStream(string target_path, FileMode mode)`
#### `FileStream(String target_path, FileMode mode)`
#### `FileStream(char[] target_path, FileMode mode)`

Opens a file at `target_path` using the specified [`FileMode`](Enums.md#enum-filemode).

- **Parameters:**
  - `target_path` — Path to the file. If `null` (or `target_path.data == null` for `String`), it is coerced to an empty path (`""`) rather than throwing `ArgumentNullException`, which then fails in `native_open`.
  - `mode` — One of `FileMode.READ`, `FileMode.WRITE`, `FileMode.APPEND`, or `FileMode.READ_WRITE`.
- **Throws:**
  - `FileNotFoundException` if `native_open` returns `< 0L` and `mode == FileMode.READ`.
  - `IOException` (`"Could not open file stream"`) if `native_open` returns `< 0L` in any other mode (`WRITE`, `APPEND`, `READ_WRITE`).

### Destructor

#### `~FileStream()`

Calls `this.close()` to release the underlying OS file handle if it has not already been closed.

---

## Public Methods

### `read(int8[] buffer, int32 offset, int32 count)`

```solix
public int32 read(int8[] buffer, int32 offset, int32 count)
```

Reads up to `count` raw bytes from the file into `buffer` starting at `offset`, advancing the file position.

- **Parameters:**
  - `buffer` — Destination byte array.
  - `offset` — Start index within `buffer`.
  - `count` — Maximum number of bytes to read.
- **Returns:** Number of bytes read (cast from native `int64` to `int32`).
- **Throws:**
  - `IOException` (`"Stream is closed"`) if closed or handle is invalid (`< 0L`).
  - `ArgumentNullException` if `buffer` is `null`.
  - `ArgumentOutOfRangeException` if `offset < 0`, `count < 0`, `offset > buffer.length`, or `count > buffer.length - offset`.

### `write(int8[] buffer, int32 offset, int32 count)`

```solix
public void write(int8[] buffer, int32 offset, int32 count)
```

Writes `count` raw bytes from `buffer` starting at `offset` to the file at the current position.

- **Parameters:**
  - `buffer` — Source byte array.
  - `offset` — Start index within `buffer`.
  - `count` — Number of bytes to write.
- **Throws:**
  - `IOException` (`"Stream is closed"`) if closed or handle is invalid.
  - `ArgumentNullException` if `buffer` is `null`.
  - `ArgumentOutOfRangeException` if `offset < 0`, `count < 0`, `offset > buffer.length`, or `count > buffer.length - offset`.

### `read_byte()`

```solix
public int32 read_byte()
```

Reads a single byte from the file via `native_read_byte` and advances the position by 1.

- **Returns:** Unsigned byte (`0..255`), or `-1` at EOF or if the stream is closed / handle is invalid.

> [!WARNING]
> Unlike `read()`, `write()`, `write_byte()`, `seek()`, `length()`, and `position()`, `FileStream.read_byte()` does **not** throw `IOException` when called on a closed stream—it silently returns `-1`. Check `is_closed()` or `can_read()` if you need to distinguish closed state from EOF.

### `write_byte(int32 value)`

```solix
public void write_byte(int32 value)
```

Writes a single byte to the file at the current position.

- **Parameters:**
  - `value` — Byte value to write.
- **Throws:** `IOException` (`"Stream is closed"`) if closed or handle is invalid.

### `seek(int64 offset, SeekOrigin origin)`

```solix
public int64 seek(int64 offset, SeekOrigin origin)
```

Moves the file cursor by `offset` bytes relative to `origin` ([`SeekOrigin`](Enums.md#enum-seekorigin)).

- **Parameters:**
  - `offset` — Signed byte offset.
  - `origin` — `SeekOrigin.BEGIN`, `SeekOrigin.CURRENT`, or `SeekOrigin.END`.
- **Returns:** New byte offset from the beginning of the file.
- **Throws:** `IOException` (`"Stream is closed"`) if closed or handle is invalid.

### `flush()`

```solix
public void flush()
```

Flushes any OS/runtime buffered write data for the open file handle. Silent no-op if already closed or handle is invalid.

### `close()`

```solix
public void close()
```

Closes the native OS file handle (if open), sets `closed_flag = true`, and resets `os_handle` to `-1L`. Idempotent.

### `length()`

```solix
public int64 length()
```

Returns the current size of the file in bytes.

- **Returns:** File length in bytes (`int64`).
- **Throws:** `IOException` (`"Stream is closed"`) if closed or handle is invalid.

### `position()`

```solix
public int64 position()
```

Returns the current byte offset within the file via `native_tell`.

- **Returns:** Current cursor position (`int64`).
- **Throws:** `IOException` (`"Stream is closed"`) if closed or handle is invalid.

### `can_read()`

```solix
public bool can_read()
```

Returns `true` if the stream is open and was opened with `FileMode.READ` or `FileMode.READ_WRITE`.

### `can_write()`

```solix
public bool can_write()
```

Returns `true` if the stream is open and was opened with `FileMode.WRITE`, `FileMode.APPEND`, or `FileMode.READ_WRITE`.

### `can_seek()`

```solix
public bool can_seek()
```

Returns `!this.closed_flag`.

### `is_closed()`

```solix
public bool is_closed()
```

Returns `true` after `close()` has been called. This method is specific to `FileStream` and is not part of [`IStream`](IStream.md).

---

## Usage Example

```solix
import solix.io.FileStream;
import solix.io.FileMode;
import solix.io.SeekOrigin;
import solix.io.Console;

FileStream writer = new FileStream("header.bin", FileMode.WRITE);
int8[] magic = new int8[4];
magic[0] = 0x53; // 'S'
magic[1] = 0x4C; // 'L'
magic[2] = 0x58; // 'X'
magic[3] = 0x01;
writer.write(magic, 0, magic.length);
writer.flush();
writer.close();

FileStream reader = new FileStream("header.bin", FileMode.READ);
int8[] buf = new int8[4];
int32 count = reader.read(buf, 0, buf.length);
int64 total = reader.length();
reader.seek(0L, SeekOrigin.BEGIN);
int32 first_byte = reader.read_byte();
reader.close();

Console::printf("Read {}/{} bytes, first byte = {}\n", count, total, first_byte);
```
