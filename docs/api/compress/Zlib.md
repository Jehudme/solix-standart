# `Zlib`

> [!NOTE]
> Package: `solix.compress` · Source: `src/compress/Zlib.slx`

## Overview

`Zlib` provides stateless, synchronous compression and decompression using the Zlib wrapper format (RFC 1950), which wraps a DEFLATE stream with a compact 2-byte header and a trailing Adler-32 checksum. The native bridge delegates to `flate2`'s `ZlibEncoder` and `ZlibDecoder` with `Compression::default()`.

- **Blocking vs. non-blocking:** All methods execute synchronously on the calling thread and buffer full inputs and outputs in memory.
- **Thread safety:** Fully thread-safe; no mutable global or instance state.
- **Lifecycle / cleanup:** Static utility class with no resources to release.
- **Error behavior:** Invalid, truncated, or corrupted Zlib data (including raw DEFLATE or Gzip streams) triggers native runtime error `[E0334]` (`Failed to decompress buffer using algorithm 'zlib': ...`).

> [!TIP]
> Prefer `Zlib` over [`Deflate`](Deflate.md) for binary protocols where you want built-in Adler-32 corruption detection with less overhead than [`Gzip`](Gzip.md).

> [!WARNING]
> Output size is unbounded during decompression. Validate untrusted input sizes externally before calling `Zlib::decompress` or `Zlib::decompress_to_string`.

## Class `Zlib`

```solix
public class Zlib
```

### Public Methods

#### `compress`

```solix
public static int8[] compress(int8[] uncompressed_data)
```

Compresses raw bytes into a Zlib (RFC 1950) stream using the default compression level.

- **Parameters:**
  - `uncompressed_data` — Input byte buffer to compress. May be `null` or empty.
- **Returns:** A newly allocated `int8[]` containing the Zlib-framed payload, or `new int8[0]` if `uncompressed_data` is `null`.
- **Edge cases:** Returns `null` if the native encoder encounters an internal error.

#### `decompress`

```solix
public static int8[] decompress(int8[] compressed_data)
```

Decompresses a Zlib byte stream and verifies its header and Adler-32 checksum.

- **Parameters:**
  - `compressed_data` — Zlib-framed bytes. May be `null`.
- **Returns:** Decompressed raw bytes, or `new int8[0]` if `compressed_data` is `null`.
- **Errors:** Raises native runtime error `[E0334]` if the stream is malformed, truncated, or fails Adler-32 verification.

#### `compress_string` (primitive `string`)

```solix
public static int8[] compress_string(string text)
```

Wraps a primitive `string` in `solix.core.String`, encodes it as UTF-8, and compresses it with Zlib.

- **Parameters:**
  - `text` — Text to compress. If `null`, treated as `""` and compressed as an empty Zlib stream.
- **Returns:** Zlib-compressed UTF-8 bytes.

#### `compress_string` (boxed `String`)

```solix
public static int8[] compress_string(String text)
```

Encodes a boxed `String` as UTF-8 via `to_utf8_bytes()` and compresses it with Zlib.

- **Parameters:**
  - `text` — Boxed string to compress. May be `null` or have `text.data == null`.
- **Returns:** Zlib-compressed UTF-8 bytes, or `new int8[0]` if `text` or `text.data` is `null`.

#### `decompress_to_string`

```solix
public static String decompress_to_string(int8[] compressed_data)
```

Decompresses a Zlib byte stream and decodes the result as UTF-8 via `String::from_utf8_bytes`.

- **Parameters:**
  - `compressed_data` — Zlib-framed bytes containing UTF-8 text. May be `null`.
- **Returns:** A boxed `String` containing the decoded text (empty `String` if `compressed_data` is `null`).
- **Errors:** Raises native runtime error `[E0334]` if decompression fails.

## Example

```solix
import solix.compress.Zlib;
import solix.core.String;

int8[] compressed = Zlib::compress_string("Hello, Solix Zlib!");
String restored = Zlib::decompress_to_string(compressed);
```
