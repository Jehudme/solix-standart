# `Gzip`

> [!NOTE]
> Package: `solix.compress` · Source: `src/compress/Gzip.slx`

## Overview

This module declares both the `CompressionException` exception type for the `solix.compress` package and the `Gzip` static utility class for RFC 1952 Gzip compression and decompression. Under the hood, the native bridge uses `flate2`'s `GzEncoder` and `GzDecoder` at the default compression level (`Compression::default()`), adding a standard Gzip header, CRC-32 checksum, and uncompressed-length trailer.

- **Blocking vs. non-blocking:** All methods run synchronously on the calling thread and hold the full input and output buffers in memory.
- **Thread safety:** Fully thread-safe; `Gzip` is stateless.
- **Lifecycle / cleanup:** Static utility class with no open handles to close.
- **Error behavior:** Corrupted, truncated, or mismatched-format input causes the native decoder to raise runtime error `[E0334]` (`Failed to decompress buffer using algorithm 'gzip': ...`).

> [!NOTE]
> Passing `null` to `Gzip::compress`, `Gzip::decompress`, or `Gzip::compress_string(String)` returns an empty `int8[0]` without invoking native code. In contrast, `Gzip::compress_string(string)` converts `null` to `""` and compresses an empty byte buffer, producing a valid empty Gzip stream.

> [!WARNING]
> Decompression buffers the entire expanded payload in memory without a built-in output size limit. Avoid calling `Gzip::decompress` or `Gzip::decompress_to_string` on untrusted or unbounded inputs without upstream size checks (zip-bomb risk).

## Class `CompressionException`

```solix
public class CompressionException extends Exception
```

Exception class representing compression or decompression failures in `solix.compress`.

### Public Constructors

#### `CompressionException()`

```solix
public CompressionException() : super("Compression error")
```

Creates a `CompressionException` with the default message `"Compression error"`.

#### `CompressionException(string)`

```solix
public CompressionException(string message) : super(message)
```

Creates a `CompressionException` with the given primitive error message.

- **Parameters:**
  - `message` — Human-readable description of the compression failure.

#### `CompressionException(String)`

```solix
public CompressionException(String message) : super((message != null) ? message.data : "")
```

Creates a `CompressionException` from a boxed `solix.core.String` message.

- **Parameters:**
  - `message` — Error message object. If `null`, an empty message `""` is passed to `super`.

## Class `Gzip`

```solix
public class Gzip
```

### Public Methods

#### `compress`

```solix
public static int8[] compress(int8[] uncompressed_data)
```

Compresses raw bytes into a Gzip (RFC 1952) stream using the default compression level.

- **Parameters:**
  - `uncompressed_data` — Input bytes to compress. May be `null` or empty.
- **Returns:** A newly allocated `int8[]` containing the Gzip-formatted payload, or `new int8[0]` if `uncompressed_data` is `null`.
- **Edge cases:** Returns `null` if the native encoder fails internally.

#### `decompress`

```solix
public static int8[] decompress(int8[] compressed_data)
```

Decompresses a Gzip byte stream and validates its header and CRC-32 trailer.

- **Parameters:**
  - `compressed_data` — Gzip-formatted bytes. May be `null`.
- **Returns:** Decompressed raw bytes, or `new int8[0]` if `compressed_data` is `null`.
- **Errors:** Raises native runtime error `[E0334]` on invalid header, truncated stream, CRC-32 mismatch, or raw DEFLATE/Zlib input.

#### `compress_string` (primitive `string`)

```solix
public static int8[] compress_string(string text)
```

Wraps a primitive `string` in `solix.core.String`, encodes it as UTF-8, and compresses it as Gzip.

- **Parameters:**
  - `text` — Text to compress. If `null`, treated as `""`.
- **Returns:** Gzip-compressed UTF-8 bytes.

#### `compress_string` (boxed `String`)

```solix
public static int8[] compress_string(String text)
```

Encodes a boxed `String` as UTF-8 via `to_utf8_bytes()` and compresses it as Gzip.

- **Parameters:**
  - `text` — Boxed string to compress. May be `null` or have `text.data == null`.
- **Returns:** Gzip-compressed UTF-8 bytes, or `new int8[0]` if `text` or `text.data` is `null`.

#### `decompress_to_string`

```solix
public static String decompress_to_string(int8[] compressed_data)
```

Decompresses a Gzip byte stream and decodes the resulting bytes as UTF-8 via `String::from_utf8_bytes`.

- **Parameters:**
  - `compressed_data` — Gzip-formatted bytes containing UTF-8 text. May be `null`.
- **Returns:** A boxed `String` containing the decoded text (empty `String` if `compressed_data` is `null`).
- **Errors:** Raises native runtime error `[E0334]` if decompression fails.

## Example

```solix
import solix.compress.Gzip;
import solix.compress.CompressionException;
import solix.core.String;

int8[] payload = Gzip::compress_string("Hello, Solix Gzip!");
String text = Gzip::decompress_to_string(payload);

// CompressionException can be constructed and caught in application code
try {
    throw new CompressionException("corrupt stream");
} catch (CompressionException err) {
    // handle error
}
```
