# `solix.net`

Blocking cross-platform TCP/UDP sockets, a plain-text HTTP/1.1 client, and the `NetworkException` error type.

## Modules

| Module | Public Declarations | Description |
| :--- | :--- | :--- |
| [`HttpClient`](HttpClient.md) | `HttpResponse`, `HttpClient` | Synchronous HTTP/1.1 client (`GET`, `POST`, `PUT`, `DELETE`, custom `request`) over `TcpStream`. |
| [`NetworkException`](NetworkException.md) | `NetworkException` | Exception thrown for socket, resolution, timeout, and HTTP scheme/response failures. |
| [`TcpListener`](TcpListener.md) | `TcpListener` | Server-side TCP listener supporting `bind`, blocking `accept`, and RAII `close`. |
| [`TcpStream`](TcpStream.md) | `TcpStream` | Connected TCP byte/UTF-8 stream with connect/read/write timeouts and RAII `close`. |
| [`UdpSocket`](UdpSocket.md) | `UdpSocket` | Connectionless UDP datagram socket with `send_to`, `recv_from`, timeouts, and RAII `close`. |

## Common Behavior

- **Blocking I/O:** All socket and HTTP operations block the calling thread until completion, EOF, error, or configured timeout.
- **Socket handles & thread safety:** Native OS sockets are stored in a global thread-safe map keyed by `int64 socket_id` (starting at `1`). Blocking I/O clones the OS handle before executing so the global map lock is never held during network waits. Calling `close()` removes the entry and resets `socket_id` to `0` (and for `TcpStream`, shuts down both directions to wake blocked readers).
- **RAII cleanup:** `TcpListener`, `TcpStream`, and `UdpSocket` all define destructors that call `close()` when reclaimed, though calling `close()` explicitly (ideally in `finally`) is recommended for deterministic descriptor release.
- **Buffer cap:** Native `TcpStream::read` and `UdpSocket::recv_from` clamp `max_bytes` to `[1, 16 * 1024 * 1024]` (16 MiB).

> [!WARNING]
> [`HttpClient`](HttpClient.md) supports plain `http://` only. `https://` and all other URL schemes throw `NetworkException` (`[E0333]`) because TLS transport is not yet available.
