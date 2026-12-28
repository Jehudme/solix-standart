# `TcpListener`

> [!NOTE]
> Package: `solix.net` · Source: `src/net/TcpListener.slx`

## Class `TcpListener`

```solix
public class TcpListener
```

### Fields

```solix
public int64 socket_id;
```

### Public Methods & Constructors

```solix
public TcpListener(int64 handle);
public static TcpListener bind(string host_port);
public static TcpListener bind(String host_port);
public TcpStream accept();
public void close();
```
