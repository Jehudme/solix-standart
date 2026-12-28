# `StreamWriter`

> [!NOTE]
> Package: `solix.io` · Source: `src/io/StreamWriter.slx`

## Overview

`StreamWriter` writes UTF-8 encoded text and Unix newlines (`\n`) to any [`IStream`](IStream.md). It does **not** implement `IStream`.

### Buffering & UTF-8 Encoding

- `StreamWriter` maintains **no internal write buffer** of its own. Every `write(...)` encodes the string immediately via `text.to_utf8_bytes()` and forwards the bytes straight to `underlying_stream.write(byte_buffer, 0, byte_buffer.length)`.
- `write_line()` always writes a single LF byte (`0x0A`, `'\n'`), regardless of host OS.

### Lifecycle & RAII Semantics

- `close()` calls `underlying_stream.flush()` **and then** `underlying_stream.close()` (if `underlying_stream != null`), then sets `closed_flag = true`. This guarantees pending bytes are flushed before the handle closes.
- `~StreamWriter()` automatically calls `this.close()`.
- `flush()` is a silent no-op if already closed.

> [!WARNING]
> Do **not** pass a `null` `IStream` to `new StreamWriter(null)` and then write or flush: `write(String)`, `write_line()`, and `flush()` dereference `this.underlying_stream` without a null check (only `close()` checks for `null`).

> [!TIP]
> Prefer explicit `flush()` and `close()` over relying only on `~StreamWriter()`, so errors during flushing surface immediately in your control flow.

---

## Class `StreamWriter`

```solix
public class StreamWriter
```

### Constructors

#### `StreamWriter(IStream stream)`

Creates a writer targeting `stream`.

- **Parameters:**
  - `stream` — Writable [`IStream`](IStream.md) (e.g., `FileStream` opened with `WRITE`, `APPEND`, or `READ_WRITE`, or `MemoryStream`).

### Destructor

#### `~StreamWriter()`

Calls `this.close()`, which flushes and closes the wrapped stream.

---

## Public Methods

### `write(string text)`

```solix
public void write(string text)
```

UTF-8 encodes `text` and writes its bytes to the underlying stream.

- **Parameters:**
  - `text` — Text to write. If `null`, this overload returns immediately **without** checking `closed_flag`.
- **Throws:** `IOException` (`"Writer is closed"`) if closed and `text != null`.

### `write(String text)`

```solix
public void write(String text)
```

UTF-8 encodes `text` and writes its bytes to the underlying stream.

- **Parameters:**
  - `text` — Text to write. If `null` or `text.data == null`, returns without writing (after checking `closed_flag`).
- **Throws:** `IOException` (`"Writer is closed"`) if closed (even when `text == null`).

### `write_line(string text)`

```solix
public void write_line(string text)
```

Calls `write(text)` followed by `write_line()` (appending a single `\n` byte).

- **Throws:** `IOException` (`"Writer is closed"`) if closed.

### `write_line(String text)`

```solix
public void write_line(String text)
```

Calls `write(text)` followed by `write_line()` (appending a single `\n` byte).

- **Throws:** `IOException` (`"Writer is closed"`) if closed.

### `write_line()`

```solix
public void write_line()
```

Writes a single LF byte (`0x0A`, `'\n'`) to the underlying stream.

- **Throws:** `IOException` (`"Writer is closed"`) if closed.

### `flush()`

```solix
public void flush()
```

Flushes the underlying stream. Silent no-op if this writer is already closed.

### `close()`

```solix
public void close()
```

Flushes and closes the underlying stream (if non-null) and marks this writer closed. Idempotent.

---

## Usage Example

```solix
import solix.io.FileStream;
import solix.io.FileMode;
import solix.io.StreamWriter;

FileStream fs = new FileStream("output.txt", FileMode.WRITE);
StreamWriter writer = new StreamWriter(fs);

writer.write("hello, ");
writer.write_line("solix!");
writer.write_line(); // blank line ('\n')
writer.close(); // flushes and closes fs
```
