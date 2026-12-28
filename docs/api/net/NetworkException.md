# `NetworkException`

> [!NOTE]
> Package: `solix.net` · Source: `src/net/NetworkException.slx`

## Overview

`NetworkException` extends `solix.core.Exception` and is thrown across `solix.net` for DNS resolution failures, invalid/closed socket handles, bind/connect/accept/read/write/timeout errors, unsupported HTTP URL schemes (such as `https://`), and empty HTTP responses. Native socket errors format their message with the prefix `"[E0333] Network operation failed on socket: ..."`.

- **Blocking vs. non-blocking:** Pure data/exception class; no I/O.
- **Thread safety:** Safe to construct and throw on any thread.
- **Lifecycle / cleanup:** Managed by ARC like any standard object.

## Class `NetworkException`

```solix
public class NetworkException extends Exception
```

### Public Constructors

#### `NetworkException()`

```solix
public NetworkException() : super("Network error")
```

Creates a `NetworkException` with the default message `"Network error"`.

#### `NetworkException(string)`

```solix
public NetworkException(string message) : super(message)
```

Creates a `NetworkException` with the specified primitive error message.

- **Parameters:**
  - `message` — Human-readable error description.

#### `NetworkException(String)`

```solix
public NetworkException(String message) : super((message != null) ? message.data : "")
```

Creates a `NetworkException` from a boxed `solix.core.String`.

- **Parameters:**
  - `message` — Error message object. If `null`, an empty message `""` is passed to `super`.

## Example

```solix
import solix.net.HttpClient;
import solix.net.NetworkException;

try {
    HttpClient::get("https://example.com/status");
} catch (NetworkException err) {
    // Handles "[E0333] Unsupported URL scheme 'https://'..."
    string reason = err.get_message();
}
```
