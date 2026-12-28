# `StreamReader`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/StreamReader.slx`

## Overview

`StreamReader` is a high-level UTF-8 text reader that wraps any [`IStream`](IStream.md) by delegating internally to a [`BufferedReader`](BufferedReader.md) with its default `4096`-byte buffer. It adds `read_to_end()` on top of `read()` and `read_line()`.

It does **not** implement `IStream` and has no buffer-size constructor overload (use [`BufferedReader`](BufferedReader.md) directly if you need a custom buffer size).

### Buffering & UTF-8 vs. Raw Bytes

- `read_line()` and `read_to_end()` collect raw bytes into a [`MemoryStream`](MemoryStream.md) and decode them as UTF-8 via `String::from_utf8_bytes(...)`.
- **`read()` returns a raw unsigned byte (`0..255`), not a decoded UTF-8 character.** For multi-byte UTF-8 input, prefer `read_line()` or `read_to_end()`.

### Lifecycle & RAII Semantics

- `close()` closes the internal `BufferedReader`, which closes the wrapped `IStream`.
- `~StreamReader()` automatically calls `this.close()`.
- Calling `read()`, `read_line()`, or `read_to_end()` after `close()` throws `IOException("Reader is closed")`.

> [!WARNING]
> Calling `reader.close()` closes the underlying `IStream` as well. Do not continue reading from or seeking the underlying stream while `StreamReader` is active or after closing it.

---

## Class `StreamReader`

```solix
public class StreamReader
```

### Constructors

#### `StreamReader(IStream stream)`

Creates a `StreamReader` backed by a new `BufferedReader(stream)` (4096-byte buffer).

- **Parameters:**
  - `stream` — Source [`IStream`](IStream.md) to read from. May be `null` (acts as an empty stream).

### Destructor

#### `~StreamReader()`

Calls `this.close()`, closing the internal `BufferedReader` and its underlying `IStream`.

---

## Public Methods

### `read()`

```solix
public int32 read()
```

Delegates to [`BufferedReader.read()`](BufferedReader.md#read) and returns the next **raw byte**.

- **Returns:** Unsigned byte value (`0..255`), or `-1` at end of stream.
- **Throws:** `IOException` (`"Reader is closed"`) if closed.

### `read_line()`

```solix
public String read_line()
```

Delegates to [`BufferedReader.read_line()`](BufferedReader.md#read_line). Handles `\n`, `\r\n`, and bare `\r`, decoding each line as UTF-8.

- **Returns:** Next line without its line terminator, empty `String` (`""`) for blank lines, or `null` at EOF with no bytes remaining.
- **Throws:** `IOException` (`"Reader is closed"`) if closed.

### `read_to_end()`

```solix
public String read_to_end()
```

Reads every remaining byte from the current buffer/stream position into a `MemoryStream(256)` until `read()` returns `-1`, then decodes the complete payload via `String::from_utf8_bytes(...)`.

- **Returns:** All remaining text decoded as UTF-8, or an empty `String` (`""`) if already at EOF.
- **Throws:** `IOException` (`"Reader is closed"`) if closed.

> [!TIP]
> For large files, prefer looping over `read_line()` instead of `read_to_end()` so the entire file is not held in memory at once.

### `close()`

```solix
public void close()
```

Closes the internal `BufferedReader` (and therefore the underlying `IStream`) and marks this reader closed. Safe to call multiple times.

---

## Usage Example

```solix
import solix.io.FileStream;
import solix.io.FileMode;
import solix.io.StreamReader;
import solix.io.Console;
import solix.core.String;

FileStream fs = new FileStream("notes.txt", FileMode.READ);
StreamReader reader = new StreamReader(fs);

String all_text = reader.read_to_end();
reader.close(); // also closes fs

Console::println(all_text);
```
