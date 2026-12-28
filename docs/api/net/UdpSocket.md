# `UdpSocket`

> [!NOTE]
> Package: `solix.net` · Source: `src/net/UdpSocket.slx`

## Overview

`UdpSocket` wraps a connectionless OS UDP socket stored in the native socket table under `int64 socket_id`. It supports binding to a local address, sending datagrams to explicit targets, receiving datagrams (payload only), configuring read/write timeouts, and RAII cleanup.

- **Blocking vs. non-blocking:** `send_to` and `recv_from` execute synchronously on the calling thread. `recv_from` blocks until a datagram arrives, a configured timeout expires, or an error occurs.
- **Thread safety:** The native bridge briefly locks the global socket table to clone the OS handle before calling `send_to` / `recv_from`, allowing concurrent sends and receives without holding the map lock.
- **Lifecycle / cleanup:** `~UdpSocket()` calls `close()` automatically when reclaimed. Calling `close()` explicitly (idempotent; resets `socket_id` to `0`) is recommended to free the bound port immediately.
- **Buffer limit & truncation:** Native `recv_from` clamps `max_bytes` to `[1, 16 * 1024 * 1024]` (16 MiB). If an incoming datagram is larger than `max_bytes`, the excess bytes are silently discarded by the OS UDP stack.
- **No sender address:** `recv_from` discards the remote peer's `SocketAddr` in the native bridge and returns only the payload bytes.

> [!WARNING]
> Passing `timeout_ms <= 0` to `set_read_timeout` or `set_write_timeout` **clears** the timeout and reverts the socket to infinite blocking.

> [!NOTE]
> `UdpSocket` does not provide a `recv_from` variant that returns the sender's IP/port, so request-reply protocols must embed reply addressing in the payload or use [`TcpStream`](TcpStream.md).

## Class `UdpSocket`

```solix
public class UdpSocket
```

### Fields

#### `socket_id`

```solix
public int64 socket_id
```

Opaque handle referencing the UDP socket in the native socket table. Positive while open; reset to `0` by `close()`.

### Public Constructor & Destructor

#### `UdpSocket(int64)`

```solix
public UdpSocket(int64 handle)
```

Wraps an existing raw native socket ID. Prefer `UdpSocket::bind(...)`.

- **Parameters:**
  - `handle` — Native socket table ID.

#### `~UdpSocket()`

Calls `this.close()` automatically when the `UdpSocket` is reclaimed.

### Public Methods

#### `bind` (primitive `string` / boxed `String`)

```solix
public static UdpSocket bind(string host_port)
public static UdpSocket bind(String host_port)
```

Binds a UDP socket to the local `host_port` address (use `"127.0.0.1:0"` or `"0.0.0.0:0"` for an ephemeral port).

- **Parameters:**
  - `host_port` — Local address and port string.
- **Returns:** A bound `UdpSocket`.
- **Throws:** `NetworkException` (`[E0333]`) if `host_port` is `null` or binding fails.

#### `send_to` (primitive `string` / boxed `String`)

```solix
public int32 send_to(int8[] buffer, string target_address)
public int32 send_to(int8[] buffer, String target_address)
```

Sends a single UDP datagram to `target_address`.

- **Parameters:**
  - `buffer` — Datagram payload bytes. May be `null`.
  - `target_address` — Destination `"host:port"` string. May be `null`.
- **Returns:** Number of bytes sent, or `0` if `buffer` is `null`, `target_address` is `null`, or the socket is closed (`socket_id <= 0`).
- **Throws:** `NetworkException` (`[E0333]`) if the destination cannot be resolved, the OS send fails/times out, or the native handle is invalid.

#### `recv_from`

```solix
public int8[] recv_from(int32 max_bytes)
```

Receives a single UDP datagram into a buffer of up to `max_bytes` bytes (sender address is discarded).

- **Parameters:**
  - `max_bytes` — Maximum payload bytes to receive. Values `<= 0` return `new int8[0]`; native layer caps allocation at `16 MiB`.
- **Returns:** Newly allocated `int8[]` containing the received datagram bytes, or `new int8[0]` if `socket_id <= 0` or `max_bytes <= 0`.
- **Throws:** `NetworkException` (`[E0333]`) on receive error, timeout, or invalid native handle.

#### `set_read_timeout`

```solix
public bool set_read_timeout(int32 timeout_ms)
```

Sets or clears the OS receive timeout on this UDP socket.

- **Parameters:**
  - `timeout_ms` — Timeout in milliseconds. Values `<= 0` clear the timeout (infinite blocking).
- **Returns:** `true` on success; `false` if `socket_id <= 0` or the native call fails.
- **Throws:** `NetworkException` (`[E0333]`) if the handle is invalid or the OS rejects the setting.

#### `set_write_timeout`

```solix
public bool set_write_timeout(int32 timeout_ms)
```

Sets or clears the OS send timeout on this UDP socket.

- **Parameters:**
  - `timeout_ms` — Timeout in milliseconds. Values `<= 0` clear the timeout (infinite blocking).
- **Returns:** `true` on success; `false` if `socket_id <= 0` or the native call fails.
- **Throws:** `NetworkException` (`[E0333]`) if the handle is invalid or the OS rejects the setting.

#### `close`

```solix
public void close()
```

Removes the socket from the native socket table, closes the underlying OS UDP socket, and sets `socket_id` to `0`. Idempotent.

## Example

```solix
import solix.net.UdpSocket;

UdpSocket sock = UdpSocket::bind("127.0.0.1:0");
try {
    sock.set_read_timeout(1500);
    sock.set_write_timeout(1500);

    int8[] payload = new int8[3];
    payload[0] = (int8)85; // 'U'
    payload[1] = (int8)68; // 'D'
    payload[2] = (int8)80; // 'P'

    sock.send_to(payload, "127.0.0.1:9000");
    int8[] reply = sock.recv_from(1500);
} finally {
    sock.close();
}
```
