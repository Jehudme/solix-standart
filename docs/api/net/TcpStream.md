# `TcpStream`

> [!NOTE]
> Package: `solix.net` · Source: `src/net/TcpStream.slx`

## Overview

`TcpStream` represents a connected TCP byte stream backed by an OS socket stored in the native socket table under `int64 socket_id`. It supports blocking connects (with or without timeout), per-operation read/write timeouts, raw byte I/O, UTF-8 string helpers, and deterministic or RAII close.

- **Blocking vs. non-blocking:** `connect`, `read`, `read_string`, `write`, and `write_string` block the calling thread until data/completion, EOF, error, or timeout.
- **Thread safety:** Every native operation briefly locks the global socket table to clone the OS handle, then performs blocking I/O outside the lock. Calling `close()` removes the entry and invokes `shutdown(Shutdown::Both)` on the OS stream so any threads currently blocked inside `read()` wake up immediately.
- **Lifecycle / cleanup:** `~TcpStream()` invokes `close()` automatically on destruction (confirmed by `TestNet::test_tcp_stream_utf8_and_raii_cleanup` to send immediate EOF to the peer). Prefer explicit `close()` inside `finally` when releasing sockets inside long-lived scopes.
- **Buffer limit:** The native `read` implementation clamps `max_bytes` to `[1, 16 * 1024 * 1024]` (16 MiB). The Solix wrapper returns `new int8[0]` early when `max_bytes <= 0` or `socket_id <= 0`.

> [!WARNING]
> Calling `set_read_timeout(timeout_ms)` or `set_write_timeout(timeout_ms)` with `timeout_ms <= 0` **clears** the timeout and reverts the socket to infinite blocking. Likewise, `connect_timeout(host_port, timeout_ms)` falls back to a blocking `connect` with no timeout when `timeout_ms <= 0`.

> [!NOTE]
> `connect_timeout` resolves all addresses for `host_port` and tries each one sequentially with the full `timeout_ms` budget per address—not a single shared deadline across all addresses.

## Class `TcpStream`

```solix
public class TcpStream
```

### Fields

#### `socket_id`

```solix
public int64 socket_id
```

Opaque handle referencing the stream in the native socket table. Positive while open; reset to `0` by `close()`.

### Public Constructor & Destructor

#### `TcpStream(int64)`

```solix
public TcpStream(int64 handle)
```

Wraps an existing raw native socket ID. Prefer `connect(...)`, `connect_timeout(...)`, or [`TcpListener::accept()`](TcpListener.md).

- **Parameters:**
  - `handle` — Native socket table ID.

#### `~TcpStream()`

Calls `this.close()` automatically when the `TcpStream` is reclaimed, closing the OS handle and sending EOF/FIN to the peer.

### Public Methods

#### `connect` (primitive `string` / boxed `String`)

```solix
public static TcpStream connect(string host_port)
public static TcpStream connect(String host_port)
```

Opens a TCP connection to `host_port` with no connect timeout.

- **Parameters:**
  - `host_port` — Target address and port (e.g., `"127.0.0.1:8080"` or `"example.com:80"`).
- **Returns:** A connected `TcpStream`.
- **Throws:** `NetworkException` (`[E0333]`) if `host_port` is `null` (the `string` overload converts `null` to `""`, which then fails to connect) or if DNS resolution / TCP connect fails.

#### `connect_timeout` (primitive `string` / boxed `String`)

```solix
public static TcpStream connect_timeout(string host_port, int32 timeout_ms)
public static TcpStream connect_timeout(String host_port, int32 timeout_ms)
```

Opens a TCP connection with a per-address timeout in milliseconds.

- **Parameters:**
  - `host_port` — Target address and port.
  - `timeout_ms` — Timeout in milliseconds. Values `<= 0` fall back to blocking `connect` with no timeout.
- **Returns:** A connected `TcpStream`.
- **Throws:** `NetworkException` (`[E0333]`) on `null` address, DNS resolution failure, timeout expiration, or connection error.

#### `set_read_timeout`

```solix
public bool set_read_timeout(int32 timeout_ms)
```

Sets or clears the OS read timeout on this socket.

- **Parameters:**
  - `timeout_ms` — Read timeout in milliseconds. Pass `<= 0` to clear the timeout (block indefinitely).
- **Returns:** `true` if updated successfully; `false` if `socket_id <= 0` or the native call fails.
- **Throws:** `NetworkException` (`[E0333]`) if the socket ID is missing from the native table or the OS rejects the timeout.

#### `set_write_timeout`

```solix
public bool set_write_timeout(int32 timeout_ms)
```

Sets or clears the OS write timeout on this socket.

- **Parameters:**
  - `timeout_ms` — Write timeout in milliseconds. Pass `<= 0` to clear the timeout (block indefinitely).
- **Returns:** `true` if updated successfully; `false` if `socket_id <= 0` or the native call fails.
- **Throws:** `NetworkException` (`[E0333]`) if the socket ID is missing from the native table or the OS rejects the timeout.

#### `write`

```solix
public int32 write(int8[] buffer)
```

Writes bytes from `buffer` to the TCP stream using a single OS `write` call.

- **Parameters:**
  - `buffer` — Byte buffer to transmit. May be `null`.
- **Returns:** Number of bytes written (may be less than `buffer.length` on partial writes), or `0` if `buffer` is `null` or the stream is closed (`socket_id <= 0`).
- **Throws:** `NetworkException` (`[E0333]`) on write error, timeout, or invalid native handle.

> [!TIP]
> Because `write` performs a single underlying OS write, check the returned byte count when sending large payloads over congested or non-loopback links.

#### `write_string` (primitive `string` / boxed `String`)

```solix
public int32 write_string(string text)
public int32 write_string(String text)
```

Encodes `text` as UTF-8 bytes (`to_utf8_bytes()`) and writes them to the stream via `write(int8[])`.

- **Parameters:**
  - `text` — UTF-8 text to send. If `null` (or `text.data == null`), returns `0`.
- **Returns:** Number of UTF-8 bytes written.
- **Throws:** `NetworkException` (`[E0333]`) on write error or timeout.

#### `read`

```solix
public int8[] read(int32 max_bytes)
```

Reads up to `max_bytes` from the stream. Blocks until at least 1 byte is available, the peer closes the connection (EOF), a timeout expires, or an error occurs.

- **Parameters:**
  - `max_bytes` — Maximum bytes to read. Values `<= 0` return `new int8[0]`; native layer caps allocation at `16 MiB` (`16 * 1024 * 1024`).
- **Returns:** A newly allocated `int8[]` containing the bytes read. An empty array (`length == 0`) indicates EOF (or closed stream / non-positive `max_bytes`).
- **Throws:** `NetworkException` (`[E0333]`) on read error, timeout, or invalid native handle.

#### `read_string`

```solix
public String read_string(int32 max_bytes)
```

Reads up to `max_bytes` via `read(int32)` and decodes them with `String::from_utf8_bytes`.

- **Parameters:**
  - `max_bytes` — Maximum bytes to read (capped natively at `16 MiB`).
- **Returns:** Decoded boxed `String`, or `""` on EOF or if `max_bytes <= 0` / stream closed.
- **Throws:** `NetworkException` (`[E0333]`) on read error or timeout.

> [!WARNING]
> Reading an arbitrary byte count with `read_string` can split a multi-byte UTF-8 character across chunk boundaries. For framed text protocols, read raw bytes with `read(int32)` and decode complete messages.

#### `close`

```solix
public void close()
```

Removes the stream from the native socket table, calls `shutdown(Shutdown::Both)` to wake any threads blocked in `read()`, and sets `socket_id` to `0`. Idempotent.

## Example

```solix
import solix.core.String;
import solix.net.TcpStream;

TcpStream stream = TcpStream::connect_timeout("127.0.0.1:8080", 2000);
try {
    stream.set_read_timeout(1500);
    stream.set_write_timeout(1500);
    stream.write_string("café 🚀");
    String reply = stream.read_string(4096);
} finally {
    stream.close();
}
```
