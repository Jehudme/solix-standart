# `HttpClient`

> [!NOTE]
> Package: `solix.net` · Source: `src/net/HttpClient.slx`

## Overview

`HttpClient` is a synchronous, plain-text HTTP/1.1 client built directly on top of [`TcpStream`](TcpStream.md), paired with the `HttpResponse` data class. It supports `GET`, `POST`, `PUT`, `DELETE`, and arbitrary HTTP verbs with optional request body and custom headers.

- **Blocking vs. non-blocking:** Every call blocks the calling thread for DNS resolution, TCP connect, request write, and reading the entire response into memory.
- **Thread safety:** `HttpClient` is stateless and safe to call concurrently from multiple threads; each request opens and closes its own dedicated `TcpStream`. `HttpResponse` is a plain mutable DTO and is not internally synchronized.
- **Lifecycle / cleanup:** Connections are opened with `Connection: close` and deterministically closed in a `finally` block inside `request(...)`. There is no connection pool or keep-alive reuse.
- **Supported protocol features:**
  - Plain `http://` URLs (scheme optional; defaults to port `:80` if no `:` appears in host).
  - Automatic `Host` and `Connection: close` headers (any caller-supplied `Host` or `Connection` header is ignored, case-insensitively).
  - Automatic `Content-Length` header computed from the UTF-8 byte length of `body` when `body` is non-empty and the caller did not supply `Content-Length`.
  - Strips `#fragment` from the URL before sending the request target.
  - Handles both `Content-Length` responses and `Transfer-Encoding: chunked` decoding.
- **Known caveats / limitations:**
  - **No HTTPS / TLS:** URLs starting with `https://` (or any scheme other than `http://`) throw `NetworkException` (`[E0333]`).
  - **No timeouts:** `HttpClient` does not configure read/write or connect timeouts on the underlying `TcpStream`, so unresponsive servers can block indefinitely.
  - **No redirects, cookies, or gzip decoding:** `3xx` responses are returned as-is; compressed bodies are not automatically inflated.
  - **Naive host/port detection:** Port defaulting checks `!host_port.contains(":")`, so bare IPv6 literals without brackets/port are not handled specially.
  - **Chunked/header parsing:** Response headers are lowercased in `HttpResponse.headers`; duplicate header names overwrite earlier values. Reading headers re-concatenates accumulated chunks on every `16384`-byte read until `\r\n\r\n` is seen (quadratic for very large header blocks). If no `\r\n\r\n` separator is present, `status_code` is `0` and the entire raw response is returned in `body`.

> [!WARNING]
> Do not use `HttpClient` for `https://` endpoints or untrusted/slow external services without understanding that TLS is unimplemented and socket calls have no built-in timeout.

> [!NOTE]
> `HttpResponse.get_header` performs a case-insensitive lookup by lowercasing `header_name` before querying `headers`. If you construct an `HttpResponse` directly, store header keys in lowercase so `get_header` can find them.

## Class `HttpResponse`

```solix
public class HttpResponse
```

Represents a parsed HTTP/1.1 response.

### Fields

#### `status_code`

```solix
public int32 status_code
```

Numeric HTTP status code parsed from the status line (e.g., `200`, `404`), or `0` if the response lacked a valid `\r\n\r\n` header terminator or parseable status code.

#### `reason_phrase`

```solix
public String reason_phrase
```

Reason phrase from the status line (e.g., `"OK"`). Initialized to `""` if `null` was passed to the constructor or omitted by the server.

#### `headers`

```solix
public HashMap<String, String> headers
```

Response header map with **lowercased** keys (populated by `HttpClient::request`). Initialized to an empty `HashMap<String, String>` if `null` is passed to the constructor. Duplicate response header names overwrite earlier entries.

#### `body`

```solix
public String body
```

Response payload decoded as UTF-8 via `String::from_utf8_bytes` (with chunked framing stripped when `Transfer-Encoding` contains `"chunked"`). Initialized to `""` if `null` is passed to the constructor.

### Public Constructor

#### `HttpResponse`

```solix
public HttpResponse(
    int32 initial_status,
    String initial_reason,
    HashMap<String, String> initial_headers,
    String initial_body
)
```

Constructs an `HttpResponse`, normalizing `null` arguments for `initial_reason`, `initial_headers`, and `initial_body` to empty defaults.

- **Parameters:**
  - `initial_status` — Numeric HTTP status code.
  - `initial_reason` — Reason phrase (defaults to `""` if `null`).
  - `initial_headers` — Header map (defaults to an empty `HashMap<String, String>` if `null`).
  - `initial_body` — Response body text (defaults to `""` if `null`).

### Public Methods

#### `is_ok`

```solix
public bool is_ok()
```

Checks whether `status_code` is in the HTTP 2xx success range (`200 <= status_code < 300`).

- **Returns:** `true` for 2xx status codes; `false` otherwise.

#### `get_header` (primitive `string`)

```solix
public String get_header(string header_name)
```

Looks up a response header case-insensitively.

- **Parameters:**
  - `header_name` — Header name to look up. May be `null`.
- **Returns:** The header value `String`, or `null` if `header_name` is `null` or not present.

#### `get_header` (boxed `String`)

```solix
public String get_header(String header_name)
```

Looks up a response header case-insensitively by querying `this.headers.get_or_default(header_name.to_lower(), null)`.

- **Parameters:**
  - `header_name` — Header name to look up. May be `null`.
- **Returns:** The header value `String`, or `null` if `header_name` is `null`, `this.headers` is `null`, or the header is absent.

## Class `HttpClient`

```solix
public class HttpClient
```

Static HTTP/1.1 client methods. Every convenience method delegates to `HttpClient::request(String, String, String, HashMap<String, String>)`.

### Public Methods

#### `get` (primitive `string` / boxed `String`)

```solix
public static String get(string url)
public static String get(String url)
```

Sends an HTTP `GET` request and returns only the response body string.

- **Parameters:**
  - `url` — Target `http://` URL (or schemeless `host[:port]/path`).
- **Returns:** `response.body` regardless of status code (does **not** throw on 4xx/5xx responses).
- **Throws:** `NetworkException` on invalid/empty URL, unsupported scheme (including `https://`), socket/DNS failure, or empty response.

#### `get_response` (primitive `string` / boxed `String`)

```solix
public static HttpResponse get_response(string url)
public static HttpResponse get_response(String url)
```

Sends an HTTP `GET` request and returns the full `HttpResponse`.

- **Parameters:**
  - `url` — Target `http://` URL.
- **Returns:** Parsed `HttpResponse`.
- **Throws:** `NetworkException` on invalid/empty URL, unsupported scheme, connection failure, or empty response.

#### `post` (primitive `string` / boxed `String`)

```solix
public static HttpResponse post(string url, string body)
public static HttpResponse post(String url, String body)
```

Sends an HTTP `POST` request with the given UTF-8 body and no custom headers.

- **Parameters:**
  - `url` — Target `http://` URL.
  - `body` — Request body text. The `string` overload converts `null` to `""`; the `String` overload treats `null` or empty as no body.
- **Returns:** Parsed `HttpResponse`.
- **Throws:** `NetworkException` on invalid/empty URL, unsupported scheme, connection failure, or empty response.

#### `put` (primitive `string` / boxed `String`)

```solix
public static HttpResponse put(string url, string body)
public static HttpResponse put(String url, String body)
```

Sends an HTTP `PUT` request with the given UTF-8 body and no custom headers.

- **Parameters:**
  - `url` — Target `http://` URL.
  - `body` — Request body text.
- **Returns:** Parsed `HttpResponse`.
- **Throws:** `NetworkException` on invalid/empty URL, unsupported scheme, connection failure, or empty response.

#### `delete` (primitive `string` / boxed `String`)

```solix
public static HttpResponse delete(string url)
public static HttpResponse delete(String url)
```

Sends an HTTP `DELETE` request with no body or custom headers.

- **Parameters:**
  - `url` — Target `http://` URL.
- **Returns:** Parsed `HttpResponse`.
- **Throws:** `NetworkException` on invalid/empty URL, unsupported scheme, connection failure, or empty response.

#### `request` (2-arg primitive `string`)

```solix
public static HttpResponse request(string method, string url)
```

Sends an HTTP request with the given method and no body or custom headers. If `method` is `null`, defaults to `"GET"`.

- **Parameters:**
  - `method` — HTTP verb (uppercased automatically; defaults to `"GET"` if `null` or empty).
  - `url` — Target `http://` URL.
- **Returns:** Parsed `HttpResponse`.
- **Throws:** `NetworkException` on invalid URL, unsupported scheme, socket error, or empty response.

#### `request` (3-arg primitive `string`)

```solix
public static HttpResponse request(string method, string url, string body)
```

Sends an HTTP request with the given method and body and no custom headers.

- **Parameters:**
  - `method` — HTTP verb (defaults to `"GET"` if `null` or empty).
  - `url` — Target `http://` URL.
  - `body` — Request payload, or `null` for an empty body.
- **Returns:** Parsed `HttpResponse`.
- **Throws:** `NetworkException` on invalid URL, unsupported scheme, socket error, or empty response.

#### `request` (4-arg boxed `String`)

```solix
public static HttpResponse request(
    String method,
    String url,
    String body,
    HashMap<String, String> custom_headers
)
```

Full-featured HTTP/1.1 request method used by all other `HttpClient` overloads.

- **Parameters:**
  - `method` — HTTP method (uppercased; defaults to `"GET"` if `null` or empty).
  - `url` — Target `http://` URL (trimmed; `#fragment` stripped; defaults to path `"/"` and port `:80`).
  - `body` — Optional UTF-8 request body. May be `null` or empty.
  - `custom_headers` — Optional map of request headers. Entries with `null` keys or values are skipped. `Host` and `Connection` are ignored because `HttpClient` manages them.
- **Returns:** Parsed `HttpResponse` containing `status_code`, `reason_phrase`, lowercased `headers`, and UTF-8 `body`.
- **Throws:** `NetworkException` (`[E0333]`) if:
  - `url` is `null`, empty, or missing a host;
  - URL scheme is `https://` or anything other than `http://`;
  - TCP connect/write/read fails; or
  - the server closes the connection without sending any bytes.

## Example

```solix
import solix.collections.HashMap;
import solix.core.String;
import solix.net.HttpClient;
import solix.net.HttpResponse;

HashMap<String, String> headers = new HashMap<String, String>();
headers.put(new String("Content-Type"), new String("application/json"));

HttpResponse resp = HttpClient::request(
    new String("POST"),
    new String("http://127.0.0.1:8080/items"),
    new String("{\"name\":\"widget\"}"),
    headers
);

if (resp.is_ok()) {
    String ct = resp.get_header("Content-Type");
    String body = resp.body;
}
```
