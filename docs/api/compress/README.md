# `solix.compress`

Lossless compression and decompression utilities for byte buffers and UTF-8 strings backed by native `flate2` streams.

## Modules

| Module | Public Declarations | Wire Format | Description |
| :--- | :--- | :--- | :--- |
| [`Deflate`](Deflate.md) | `Deflate` | Raw DEFLATE (RFC 1951) | Raw deflate compression without container header or checksum. |
| [`Gzip`](Gzip.md) | `CompressionException`, `Gzip` | Gzip (RFC 1952) | Gzip container compression (header, CRC-32, length trailer) plus the package exception type. |
| [`Zlib`](Zlib.md) | `Zlib` | Zlib (RFC 1950) | Zlib stream compression with header and Adler-32 integrity checksum. |

## Choosing a Format

- Use [`Gzip`](Gzip.md) for `.gz` files, HTTP `Content-Encoding: gzip`, and general interoperability where a CRC-32 checksum and standard file trailer are expected.
- Use [`Zlib`](Zlib.md) for embedded binary protocols, PNG chunks, or streams that need a compact header with an Adler-32 checksum.
- Use [`Deflate`](Deflate.md) when framing and integrity checks are handled externally (for example, inside ZIP archives).

> [!NOTE]
> `CompressionException` is declared in [`src/compress/Gzip.slx`](Gzip.md) rather than its own module file, so import `solix.compress.Gzip` or `solix.compress.*` if you reference it directly.

> [!TIP]
> All three codecs share the exact same static method surface (`compress`, `decompress`, `compress_string`, `decompress_to_string`) and are safe to call concurrently from multiple threads.
