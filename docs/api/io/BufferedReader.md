# `BufferedReader`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/BufferedReader.slx`

## Overview

`BufferedReader` wraps an [`IStream`](IStream.md) with an internal `int8[]` prefetch buffer (default `4096` bytes) to drastically reduce underlying `read()` calls during byte-by-byte and line-by-line consumption.

It does **not** implement `IStream` itself; it exposes `read()`, `read_line()`, and `close()`.

### Buffering Behavior

- When the internal buffer is exhausted (`buffer_position >= buffer_length`), `fill_buffer()` calls `underlying_stream.read(internal_buffer, 0, buffer_capacity)`.
- If `underlying_stream` is `null`, `fill_buffer()` leaves `buffer_length = 0`, so `read()` returns `-1` (EOF) rather than throwing a null-reference error.

### Raw Bytes vs. UTF-8 Text

- `read()` returns **raw unsigned byte values** (`0..255`), not decoded UTF-8 code points. Multi-byte UTF-8 characters arrive as individual bytes across consecutive calls.
- `read_line()` accumulates raw bytes into an internal `MemoryStream(64)` until `\n`, `\r`, `\r\n`, or EOF, then decodes the full line once with `String::from_utf8_bytes(...)`.

### Lifecycle & RAII Semantics

- `BufferedReader` takes **closing ownership** of the wrapped `IStream`: `close()` calls `underlying_stream.close()` (if non-null) and sets `closed_flag = true`.
- `~BufferedReader()` automatically calls `this.close()`.
- Calling `read()` or `read_line()` after `close()` throws `IOException("Reader is closed")`.

> [!WARNING]
> Do **not** read or `seek()` directly on the underlying `IStream` while using a `BufferedReader`. The reader holds prefetched bytes in memory, so manipulating the underlying stream cursor will cause skipped or duplicated bytes.

---

## Class `BufferedReader`

```solix
public class BufferedReader
```

### Constructors

#### `BufferedReader(IStream stream)`

Creates a buffered reader over `stream` using the default `4096`-byte buffer.

- **Parameters:**
  - `stream` — Source [`IStream`](IStream.md) to read from. May be `null` (behaves as an immediately empty stream).

#### `BufferedReader(IStream stream, int32 buffer_size)`

Creates a buffered reader over `stream` with a custom buffer size.

- **Parameters:**
  - `stream` — Source [`IStream`](IStream.md).
  - `buffer_size` — Buffer capacity in bytes. If `<= 0`, defaults to `4096`.

### Destructor

#### `~BufferedReader()`

Calls `this.close()`, which in turn closes the wrapped `IStream` if still open.

---

## Public Methods

### `read()`

```solix
public int32 read()
```

Reads the next raw byte from the buffer, refilling from the underlying stream when needed.

- **Returns:** Unsigned byte value (`0..255`), or `-1` at end of stream.
- **Throws:** `IOException` (`"Reader is closed"`) if `close()` has been called.

### `read_line()`

```solix
public String read_line()
```

Reads bytes until a line terminator or end of stream and decodes the line as UTF-8.

Line ending handling:
- **LF (`\n`, byte `10`):** Consumed and omitted from the returned string.
- **CRLF (`\r\n`, bytes `13, 10`):** Both bytes are consumed and omitted. If `\r` lands at the end of the internal buffer, `fill_buffer()` is called to peek for a following `\n`.
- **Bare CR (`\r`, byte `13`):** Consumed and omitted; the next byte (if not `\n`) stays buffered for the next call.
- **EOF:** Returns the accumulated bytes as a UTF-8 `String` if at least one byte was read before EOF; otherwise returns `null`.

- **Returns:** The line contents (without line terminator), empty `String` (`""`) for a blank line, or `null` when EOF is reached before any byte is read.
- **Throws:** `IOException` (`"Reader is closed"`) if `close()` has been called.

> [!TIP]
> Loop with `while ((line = reader.read_line()) != null)`—do **not** stop on `line.is_empty()`, because blank lines return an empty `String`, not `null`.

### `close()`

```solix
public void close()
```

Closes the underlying stream (if non-null) and marks this reader closed. Safe to call multiple times.

---

## Usage Example

```solix
import solix.io.FileStream;
import solix.io.FileMode;
import solix.io.BufferedReader;
import solix.io.Console;
import solix.core.String;

FileStream fs = new FileStream("server.log", FileMode.READ);
BufferedReader reader = new BufferedReader(fs, 8192);

String line = reader.read_line();
while (line != null) {
    Console::println(line);
    line = reader.read_line();
}
reader.close(); // also closes fs
```
