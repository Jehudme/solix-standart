# 06. Networking & HTTP

> [!TIP]
> `solix.net` covers low-level `TcpListener`, `TcpStream`, `UdpSocket`, and higher-level `HttpClient` requests, reporting failures via `NetworkException`.

## 1. Connecting Over TCP

```solix
package guide.net_demo;

import solix.io.Console;
import solix.net.TcpStream;

public class Main {
    public static int32 main() {
        TcpStream stream = TcpStream::connect_timeout("127.0.0.1:8080", 2000);
        stream.set_read_timeout(2000);
        stream.write_string("PING\n");
        Console::println("Sent PING");
        stream.close();
        return 0;
    }
}
```

## 2. Best Practices

- **Always set timeouts** (`connect_timeout`, `set_read_timeout`, `set_write_timeout`) on client sockets so stalled peers never hang your worker thread indefinitely.
- **Close sockets explicitly** with `close()` (or let RAII clean them up on scope exit) to free OS file descriptors.
- **Validate URL schemes** when using `HttpClient` — unsupported schemes raise `NetworkException`.

> [!WARNING]
> Socket reads, writes, and `accept()` are blocking calls. Run long-lived servers or concurrent client loops on dedicated `Thread` workers or a `ThreadPool`.

See the complete [Networking API Reference](../api/net/README.md).
