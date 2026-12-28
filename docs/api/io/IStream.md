# `IStream`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/IStream.slx`

## Overview

`IStream` is the common byte-stream contract in `solix.io`. It is implemented by:

- [`FileStream`](FileStream.md) — OS-file-backed stream supporting seekable binary I/O with a destructor that calls `close()`.
- [`MemoryStream`](MemoryStream.md) — growable in-memory `int8[]` buffer with no OS handle.

Higher-level text and buffering helpers ([`BufferedReader`](BufferedReader.md), [`StreamReader`](StreamReader.md), [`StreamWriter`](StreamWriter.md)) accept any `IStream`, decoupling UTF-8 encoding/decoding and line parsing from the underlying backing store.

### Raw Bytes vs. Text

`IStream` operates strictly on **raw bytes**:

- Bulk methods (`read`, `write`) transfer slices of signed `int8[]` arrays.
- Single-byte methods (`read_byte`, `write_byte`) use `int32` so callers can distinguish byte value `0xFF` (`255`) from end-of-stream (`-1`).
- `IStream` performs no UTF-8 decoding, line-ending translation, or buffering of its own.

### Lifecycle & Close Semantics

`IStream` itself cannot mandate a destructor. Callers holding an `IStream` reference should explicitly call `flush()` (when writing) and `close()` when finished. On the built-in implementations:

- `close()` is idempotent on both `FileStream` and `MemoryStream`.
- Calling `read`, `write`, `write_byte`, `seek`, `length`, or `position` after `close()` throws `IOException`.
- Calling `read_byte()` after `close()` returns `-1` instead of throwing.
- Capability predicates (`can_read`, `can_write`, `can_seek`) return `false` once closed.

> [!WARNING]
> Because `StreamWriter.close()`, `BufferedReader.close()`, and `StreamReader.close()` all close their wrapped `IStream`, do **not** close the same stream twice expecting different errors or keep using a stream after handing ownership to a reader/writer that closes it.

---

## Interface `IStream`

```solix
public interface IStream
```

### Method Summary

| Method | Return | Purpose |
| :--- | :--- | :--- |
| `position()` | `int64` | Returns the current byte cursor offset. |
| `length()` | `int64` | Returns the total stream length in bytes. |
| `seek(int64 offset, SeekOrigin origin)` | `int64` | Moves the stream cursor and returns the new position. |
| `can_read()` | `bool` | Reports whether reading is currently supported and open. |
| `can_write()` | `bool` | Reports whether writing is currently supported and open. |
| `can_seek()` | `bool` | Reports whether seeking is currently supported and open. |
| `read_byte()` | `int32` | Reads a single unsigned byte (`0..255`), or `-1` on EOF/closed. |
| `read(int8[] buffer, int32 offset, int32 count)` | `int32` | Reads up to `count` bytes into `buffer[offset .. offset + count)`. |
| `write_byte(int32 value)` | `void` | Writes the low 8 bits of `value` as one byte. |
| `write(int8[] buffer, int32 offset, int32 count)` | `void` | Writes `count` bytes from `buffer[offset .. offset + count)`. |
| `flush()` | `void` | Flushes buffered output to the backing store, if any. |
| `close()` | `void` | Closes the stream and releases any underlying resources. |

---

## Methods

### `position()`

```solix
int64 position()
```

Returns the current zero-based byte position in the stream.

- **Returns:** Current byte offset (`>= 0`).
- **Throws:** `IOException` if the stream is closed (in `FileStream` and `MemoryStream`).

### `length()`

```solix
int64 length()
```

Returns the total length of the stream in bytes.

- **Returns:** Total byte length (`>= 0`).
- **Throws:** `IOException` if the stream is closed (in `FileStream` and `MemoryStream`).

### `seek(int64 offset, SeekOrigin origin)`

```solix
int64 seek(int64 offset, SeekOrigin origin)
```

Sets the stream cursor to `offset` bytes relative to `origin` ([`SeekOrigin`](Enums.md#enum-seekorigin)).

- **Parameters:**
  - `offset` — Signed byte offset relative to `origin`.
  - `origin` — `SeekOrigin.BEGIN`, `SeekOrigin.CURRENT`, or `SeekOrigin.END`.
- **Returns:** The resulting byte position from the beginning of the stream.
- **Throws:** `IOException` if closed; `ArgumentOutOfRangeException` on out-of-bounds positions (e.g., negative or `> 2147483647L` on `MemoryStream`).

> [!NOTE]
> If a stream is wrapped by [`BufferedReader`](BufferedReader.md) or [`StreamReader`](StreamReader.md), calling `seek()` directly on the `IStream` will desynchronize the reader's internal prefetch buffer.

### `can_read()`

```solix
bool can_read()
```

Reports whether the stream is open and configured to allow reads.

- **Returns:** `true` if read operations are valid; `false` when closed or write-only.

### `can_write()`

```solix
bool can_write()
```

Reports whether the stream is open and configured to allow writes.

- **Returns:** `true` if write operations are valid; `false` when closed or read-only.

### `can_seek()`

```solix
bool can_seek()
```

Reports whether the stream is open and supports `seek()`.

- **Returns:** `true` if seeking is supported; `false` otherwise.

### `read_byte()`

```solix
int32 read_byte()
```

Reads one byte at the current position and advances the cursor by 1 byte.

- **Returns:** Unsigned byte value in `0..255`, or `-1` at end of stream (and when closed on `FileStream` / `MemoryStream`).

### `read(int8[] buffer, int32 offset, int32 count)`

```solix
int32 read(int8[] buffer, int32 offset, int32 count)
```

Reads up to `count` bytes from the current position into `buffer` starting at `offset`, advancing the cursor by the number of bytes actually read.

- **Parameters:**
  - `buffer` — Destination byte array.
  - `offset` — Zero-based starting index in `buffer`.
  - `count` — Maximum number of bytes to read.
- **Returns:** Actual number of bytes copied into `buffer`. Returns `0` when already at EOF on `MemoryStream` (and check for `<= 0` when writing generic `IStream` loops).
- **Throws:**
  - `IOException` if the stream is closed.
  - `ArgumentNullException` if `buffer` is `null`.
  - `ArgumentOutOfRangeException` if `offset < 0`, `count < 0`, `offset > buffer.length`, or `count > buffer.length - offset`.

### `write_byte(int32 value)`

```solix
void write_byte(int32 value)
```

Writes a single byte (the low 8 bits of `value`) at the current position and advances the cursor by 1 byte.

- **Parameters:**
  - `value` — Byte value to write.
- **Throws:** `IOException` if the stream is closed.

### `write(int8[] buffer, int32 offset, int32 count)`

```solix
void write(int8[] buffer, int32 offset, int32 count)
```

Writes `count` bytes from `buffer` starting at `offset` to the stream at the current position, advancing the cursor by `count`.

- **Parameters:**
  - `buffer` — Source byte array.
  - `offset` — Zero-based starting index in `buffer`.
  - `count` — Number of bytes to write.
- **Throws:**
  - `IOException` if the stream is closed.
  - `ArgumentNullException` if `buffer` is `null`.
  - `ArgumentOutOfRangeException` if `offset < 0`, `count < 0`, `offset > buffer.length`, or `count > buffer.length - offset` (or capacity overflow on `MemoryStream`).

### `flush()`

```solix
void flush()
```

Requests that any pending output be written to the backing store. No-op on unbuffered/memory streams or already-closed streams.

### `close()`

```solix
void close()
```

Closes the stream and releases any underlying resources (such as OS file descriptors on [`FileStream`](FileStream.md)). Calling `close()` more than once is safe.

---

## Usage Example

```solix
import solix.io.IStream;
import solix.io.MemoryStream;
import solix.io.SeekOrigin;

void copy_stream(IStream source, IStream destination) {
    if (!source.can_read() || !destination.can_write()) {
        return;
    }
    int8[] chunk = new int8[1024];
    while (true) {
        int32 n = source.read(chunk, 0, chunk.length);
        if (n <= 0) {
            break;
        }
        destination.write(chunk, 0, n);
    }
    destination.flush();
}
```
