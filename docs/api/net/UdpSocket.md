# `UdpSocket`

> [!NOTE]
> Package: `solix.net` · Source: `src/net/UdpSocket.slx`

## Class `UdpSocket`

```solix
public class UdpSocket
```

### Fields

```solix
public int64 socket_id;
```

### Public Methods & Constructors

```solix
public UdpSocket(int64 handle);
public static UdpSocket bind(string host_port);
public static UdpSocket bind(String host_port);
public int32 send_to(int8[] buffer, string target_address);
public int32 send_to(int8[] buffer, String target_address);
public int8[] recv_from(int32 max_bytes);
public bool set_read_timeout(int32 timeout_ms);
public bool set_write_timeout(int32 timeout_ms);
public void close();
```
