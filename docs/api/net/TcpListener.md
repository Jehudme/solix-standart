# `TcpListener`

> [!NOTE]
> Package: `solix.net` · Source: `src/net/TcpListener.slx`

## Overview

`TcpListener` wraps a bound OS TCP listening socket registered in the native socket table under an `int64 socket_id` handle. It accepts incoming TCP connections and returns each accepted peer as a [`TcpStream`](TcpStream.md).

- **Blocking vs. non-blocking:** `accept()` blocks the calling thread until a client connects or an error occurs. There is no non-blocking mode or accept-timeout API.
- **Thread safety:** Looking up and cloning the listener handle in the native socket map is synchronized by a global mutex; the lock is released before blocking in OS `accept()`.
- **Lifecycle / cleanup:** The destructor `~TcpListener()` calls `close()` automatically when the object is reclaimed. Calling `close()` explicitly (idempotent; resets `socket_id` to `0`) is recommended to release the bound port promptly.
- **Ephemeral ports:** Bind to `"127.0.0.1:0"` or `"0.0.0.0:0"` to let the OS assign an available port (note there is currently no `local_addr()` getter to read back the assigned port).

> [!NOTE]
> `bind` validates `host_port` via Rust's `std::net::TcpListener::bind`, accepting `"IP:port"` and `"hostname:port"` formats. IPv6 literals must use brackets (e.g., `"[::1]:8080"`).

> [!WARNING]
> Calling `accept()` after `close()` (or on a handle with `socket_id <= 0`) throws `NetworkException` (`[E0333]`).

## Class `TcpListener`

```solix
public class TcpListener
```

### Fields

#### `socket_id`

```solix
public int64 socket_id
```

Opaque handle referencing the listener in the native socket table. Positive while open; reset to `0` after `close()`.

### Public Constructor & Destructor

#### `TcpListener(int64)`

```solix
public TcpListener(int64 handle)
```

Wraps an existing raw native socket handle. Prefer the static `bind(...)` factory methods for normal use.

- **Parameters:**
  - `handle` — Native socket table ID (typically returned by a native bind call).

#### `~TcpListener()`

Calls `this.close()` automatically when the `TcpListener` is destroyed.

### Public Methods

#### `bind` (primitive `string`)

```solix
public static TcpListener bind(string host_port)
```

Wraps `host_port` in a boxed `String` (converting `null` to `""`) and delegates to `bind(String)`.

- **Parameters:**
  - `host_port` — Address and port string (e.g., `"127.0.0.1:8080"`).
- **Returns:** A bound `TcpListener`.
- **Throws:** `NetworkException` (`[E0333]`) if binding fails (invalid address, port in use, or permission denied).

#### `bind` (boxed `String`)

```solix
public static TcpListener bind(String host_port)
```

Binds a TCP listening socket to `host_port`.

- **Parameters:**
  - `host_port` — Address and port string.
- **Returns:** A bound `TcpListener` with a positive `socket_id`.
- **Throws:** `NetworkException` (`[E0333]`) if `host_port` or `host_port.data` is `null`, or if the native bind fails.

#### `accept`

```solix
public TcpStream accept()
```

Blocks until an incoming TCP client connection arrives and returns a connected [`TcpStream`](TcpStream.md).

- **Returns:** A newly created `TcpStream` representing the accepted client connection.
- **Throws:** `NetworkException` (`[E0333]`) if the listener is closed (`socket_id <= 0`), the native handle is invalid, cloning the OS handle fails, or `accept` errors.

#### `close`

```solix
public void close()
```

Removes the listener from the native socket table, closes the underlying OS socket, and sets `socket_id` to `0`. Safe to call multiple times (no-op when already closed).

## Example

```solix
import solix.core.String;
import solix.net.TcpListener;
import solix.net.TcpStream;

TcpListener listener = TcpListener::bind("127.0.0.1:8080");
try {
    TcpStream client = listener.accept();
    try {
        String request = client.read_string(4096);
        client.write_string("OK");
    } finally {
        client.close();
    }
} finally {
    listener.close();
}
```
