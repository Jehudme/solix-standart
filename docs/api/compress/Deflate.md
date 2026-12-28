# `Deflate`

> [!NOTE]
> Package: `solix.compress` · Source: `src/compress/Deflate.slx`

## Overview

`Deflate` provides stateless, synchronous compression and decompression using the raw DEFLATE format (RFC 1951) without any container header, footer, or integrity checksum. Under the hood, the native bridge delegates to `flate2`'s `DeflateEncoder` and `DeflateDecoder` using the default compression level (`Compression::default()`).

- **Blocking vs. non-blocking:** All methods execute synchronously on the calling thread and buffer the entire input and output in memory.
- **Thread safety:** Fully thread-safe; `Deflate` holds no mutable global or instance state.
- **Lifecycle / cleanup:** Static utility class with no handles or resources to close.
- **Error behavior:** Invalid, truncated, or corrupted compressed input causes the native decoder to raise runtime error `[E0334]` (`Failed to decompress buffer using algorithm 'deflate': ...`).

> [!WARNING]
> Because raw DEFLATE omits headers and checksums, it cannot reliably detect accidental bit flips unless you verify integrity externally (for example, with a CRC-32 or [`Hash::sha256`](../crypto/Hash.md)). For self-checking streams, prefer [`Gzip`](Gzip.md) or [`Zlib`](Zlib.md).

> [!NOTE]
> All methods return an empty array (`int8[0]`) or empty `String` when passed `null` instead of throwing a null-reference error.

## Class `Deflate`

```solix
public class Deflate
```

### Public Methods

#### `compress`

```solix
public static int8[] compress(int8[] uncompressed_data)
```

Compresses raw bytes into a raw DEFLATE stream using the default compression level.

- **Parameters:**
  - `uncompressed_data` — Input byte buffer to compress. May be `null` or empty.
- **Returns:** A newly allocated `int8[]` containing the compressed DEFLATE payload, or an empty `int8[0]` if `uncompressed_data` is `null`.
- **Edge cases:** Passing an empty array produces a valid empty DEFLATE stream; passing `null` skips the native call and returns `new int8[0]`. If the native encoder fails internally, it returns `null`.

#### `decompress`

```solix
public static int8[] decompress(int8[] compressed_data)
```

Decompresses a raw DEFLATE byte stream back to its original bytes.

- **Parameters:**
  - `compressed_data` — Raw DEFLATE bytes (RFC 1951). May be `null`.
- **Returns:** A newly allocated `int8[]` containing the decompressed bytes, or `new int8[0]` if `compressed_data` is `null`.
- **Errors:** Raises native runtime error `[E0334]` if `compressed_data` is not a valid or complete raw DEFLATE stream (for instance, if given Gzip- or Zlib-framed bytes).

#### `compress_string` (primitive `string`)

```solix
public static int8[] compress_string(string text)
```

Wraps a primitive `string` in `solix.core.String`, encodes it as UTF-8, and compresses it with raw DEFLATE.

- **Parameters:**
  - `text` — Text to compress. If `null`, it is treated as `""`.
- **Returns:** Compressed DEFLATE bytes for the UTF-8 representation of `text`.
- **Edge cases:** Unlike `compress_string(String)` which returns `new int8[0]` for `null`, this overload converts `null` to `new String("")` and runs the native compressor on an empty UTF-8 buffer.

#### `compress_string` (boxed `String`)

```solix
public static int8[] compress_string(String text)
```

Encodes a boxed `solix.core.String` as UTF-8 via `to_utf8_bytes()` and compresses it with raw DEFLATE.

- **Parameters:**
  - `text` — Boxed string to compress. May be `null` or have `text.data == null`.
- **Returns:** Compressed DEFLATE bytes, or `new int8[0]` if `text` or `text.data` is `null`.

#### `decompress_to_string`

```solix
public static String decompress_to_string(int8[] compressed_data)
```

Decompresses a raw DEFLATE byte stream and decodes the resulting bytes as UTF-8 using `String::from_utf8_bytes`.

- **Parameters:**
  - `compressed_data` — Raw DEFLATE bytes representing UTF-8 text. May be `null`.
- **Returns:** A boxed `String` containing the decompressed UTF-8 text (empty `String` if `compressed_data` is `null`).
- **Errors:** Raises native runtime error `[E0334]` if decompression fails.

## Example

```solix
import solix.compress.Deflate;
import solix.core.String;

String original = new String("Hello, Solix Deflate! 🚀 日本語");
int8[] compressed = Deflate::compress(original.to_utf8_bytes());
String restored = Deflate::decompress_to_string(compressed);
```
