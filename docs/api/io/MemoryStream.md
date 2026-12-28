# `MemoryStream`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/MemoryStream.slx`

## Overview

`MemoryStream` implements [`IStream`](IStream.md) over a dynamically resized managed `int8[]` array. It requires no OS file handles and performs no native I/O, making it ideal for building byte payloads, in-memory round-trips, and line/text decoding buffers (it is used internally by [`BufferedReader.read_line`](BufferedReader.md#read_line) and [`StreamReader.read_to_end`](StreamReader.md#read_to_end)).

### Buffering & Growth Strategy

- Default initial capacity is `64` bytes (also used whenever `initial_capacity <= 0` or `initial_buffer == null`).
- When a write requires more space than `buffer_capacity`, the backing array doubles (`buffer_capacity * 2`). If doubling overflows `int32` (`<= 0`) or is still smaller than `minimum_capacity`, it grows directly to `minimum_capacity`.
- Total addressable length and position are bounded by signed 32-bit `int32` (`2147483647`).

### Raw Bytes vs. Text

`MemoryStream` stores **raw bytes** (`int8[]`). `read_byte()` converts signed `int8` values back to unsigned `0..255` (`if (byte_value < 0) byte_value += 256`), and `write_byte(int32)` stores the low 8 bits via `(int8)byte_value`. Use `String::from_utf8_bytes(ms.to_array())` or wrap in [`StreamReader`](StreamReader.md)/[`StreamWriter`](StreamWriter.md) for UTF-8 text.

### Lifecycle & Close Semantics

- Holds no OS resources and defines **no destructor**.
- `close()` simply sets `closed_flag = true` (it does not free or zero `internal_buffer`).
- Once closed: `can_read()`, `can_write()`, and `can_seek()` return `false`; `read_byte()` returns `-1`; `read()`, `write()`, `write_byte()`, `seek()`, `length()`, and `position()` throw `IOException("Stream is closed")`.
- `flush()` is a no-op.
- `to_array()` does **not** check `closed_flag` and can still return a copy of the accumulated bytes after `close()`.

> [!TIP]
> Passing an `int8[]` to `new MemoryStream(data)` copies the array into an internal buffer, so later mutations to `data` will not affect the stream (and writes to the stream will not mutate `data`).

---

## Class `MemoryStream`

```solix
public class MemoryStream implements IStream
```

### Constructors

#### `MemoryStream()`

Creates an empty stream with an initial buffer capacity of `64` bytes and `position() == 0`, `length() == 0`.

#### `MemoryStream(int32 initial_capacity)`

Creates an empty stream with at least `initial_capacity` bytes pre-allocated.

- **Parameters:**
  - `initial_capacity` — Requested starting buffer size in bytes. If `<= 0`, defaults to `64`.

#### `MemoryStream(int8[] initial_buffer)`

Creates a readable, writable, seekable stream initialized with a **copy** of `initial_buffer`, with `length() == initial_buffer.length`, `capacity == initial_buffer.length`, and `position() == 0`.

- **Parameters:**
  - `initial_buffer` — Source bytes to copy. If `null`, initializes an empty stream with capacity `64`.

---

## Public Methods

### `read(int8[] destination_buffer, int32 target_offset, int32 bytes_to_read)`

```solix
public int32 read(int8[] destination_buffer, int32 target_offset, int32 bytes_to_read)
```

Copies up to `bytes_to_read` bytes from the current position into `destination_buffer` starting at `target_offset`, advancing `position()`.

- **Parameters:**
  - `destination_buffer` — Target array.
  - `target_offset` — Zero-based index in `destination_buffer`.
  - `bytes_to_read` — Maximum number of bytes to copy.
- **Returns:** Number of bytes actually read, or `0` if `position() >= length()`.
- **Throws:**
  - `IOException` (`"Stream is closed"`) if closed.
  - `ArgumentNullException` if `destination_buffer` is `null`.
  - `ArgumentOutOfRangeException` if `target_offset < 0`, `bytes_to_read < 0`, `target_offset > destination_buffer.length`, or `bytes_to_read > destination_buffer.length - target_offset`.

### `write(int8[] source_buffer, int32 source_offset, int32 bytes_to_write)`

```solix
public void write(int8[] source_buffer, int32 source_offset, int32 bytes_to_write)
```

Writes `bytes_to_write` bytes from `source_buffer` starting at `source_offset` into the stream at `position()`, expanding capacity as needed and advancing `position()`. If the write extends past the previous end, `length()` is updated to match the new `position()`.

- **Parameters:**
  - `source_buffer` — Source array.
  - `source_offset` — Zero-based index in `source_buffer`.
  - `bytes_to_write` — Number of bytes to copy. If `0`, returns immediately without resizing.
- **Throws:**
  - `IOException` (`"Stream is closed"`) if closed.
  - `ArgumentNullException` if `source_buffer` is `null`.
  - `ArgumentOutOfRangeException` if `source_offset`/`bytes_to_write` are out of bounds or if `bytes_to_write > 2147483647 - position()` (`"MemoryStream capacity overflow"`).

### `read_byte()`

```solix
public int32 read_byte()
```

Reads a single byte at `position()`, converts it to unsigned `0..255`, and advances `position()` by 1.

- **Returns:** Unsigned byte (`0..255`), or `-1` if closed or `position() >= length()`.

> [!WARNING]
> Like `FileStream.read_byte()`, calling `MemoryStream.read_byte()` after `close()` returns `-1` instead of throwing `IOException`.

### `write_byte(int32 byte_value)`

```solix
public void write_byte(int32 byte_value)
```

Writes `(int8)byte_value` at `position()`, growing the internal buffer by 1+ if needed, advancing `position()` by 1, and updating `length()` if `position()` exceeds it.

- **Parameters:**
  - `byte_value` — Value whose low 8 bits are written.
- **Throws:** `IOException` (`"Stream is closed"`) if closed.

### `seek(int64 byte_offset, SeekOrigin seek_origin)`

```solix
public int64 seek(int64 byte_offset, SeekOrigin seek_origin)
```

Moves the cursor relative to `seek_origin` ([`SeekOrigin`](Enums.md#enum-seekorigin)).

- **Parameters:**
  - `byte_offset` — Signed offset relative to `seek_origin`.
  - `seek_origin` — `SeekOrigin.BEGIN`, `SeekOrigin.CURRENT`, or `SeekOrigin.END`. (An unrecognized enum value computes from `0L`.)
- **Returns:** New cursor position as `int64`.
- **Throws:**
  - `IOException` (`"Stream is closed"`) if closed.
  - `ArgumentOutOfRangeException` if the resulting position is `< 0L` or `> 2147483647L`.

> [!NOTE]
> Seeking **past** `length()` is allowed as long as the result fits in `int32` (`<= 2147483647L`). It does not change `length()` until a subsequent write occurs.

### `flush()`

```solix
public void flush()
```

No-op; `MemoryStream` has no external backing store.

### `close()`

```solix
public void close()
```

Marks the stream closed (`closed_flag = true`). Subsequent I/O and metadata calls fail (except `read_byte()`, `to_array()`, `flush()`, and `can_*()`).

### `length()`

```solix
public int64 length()
```

Returns the number of written bytes (`stream_length`).

- **Throws:** `IOException` (`"Stream is closed"`) if closed.

### `position()`

```solix
public int64 position()
```

Returns the current byte cursor offset (`stream_position`).

- **Throws:** `IOException` (`"Stream is closed"`) if closed.

### `to_array()`

```solix
public int8[] to_array()
```

Returns a newly allocated `int8[]` containing a **copy** of the stream's bytes from index `0` to `length() - 1`.

- **Returns:** Copy of all written bytes, regardless of current `position()` or unused internal capacity.
- **Note:** Unlike `length()`/`position()`, `to_array()` works even after `close()`.

### `can_read()`

```solix
public bool can_read()
```

Returns `!this.closed_flag`.

### `can_write()`

```solix
public bool can_write()
```

Returns `!this.closed_flag`.

### `can_seek()`

```solix
public bool can_seek()
```

Returns `!this.closed_flag`.

---

## Usage Example

```solix
import solix.io.MemoryStream;
import solix.io.SeekOrigin;
import solix.core.String;

MemoryStream ms = new MemoryStream(16);
ms.write_byte(72); // 'H'
ms.write_byte(105); // 'i'
ms.seek(0L, SeekOrigin.BEGIN);

int32 first = ms.read_byte(); // 72
String text = String::from_utf8_bytes(ms.to_array()); // "Hi" (reads from 0..length)
ms.close();
```
