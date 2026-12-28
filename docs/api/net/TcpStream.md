# `TcpStream`

> [!NOTE]
> Package: `solix.net` · Source: `src/net/TcpStream.slx`

## Class `TcpStream`

```solix
public class TcpStream
```

### Fields

```solix
public int64 socket_id;
```

### Public Methods & Constructors

```solix
public TcpStream(int64 handle);
public static TcpStream connect(string host_port);
public static TcpStream connect(String host_port);
public static TcpStream connect_timeout(string host_port, int32 timeout_ms);
public static TcpStream connect_timeout(String host_port, int32 timeout_ms);
public bool set_read_timeout(int32 timeout_ms);
public bool set_write_timeout(int32 timeout_ms);
public int32 write(int8[] buffer);
public int32 write_string(string text);
public int32 write_string(String text);
public int8[] read(int32 max_bytes);
public String read_string(int32 max_bytes);
public void close();
```
