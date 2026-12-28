# `solix.crypto`

Cryptographic hashing (`SHA-256`, `SHA-1`, `MD5`), constant-time byte comparison, Base64 encoding/decoding, and hexadecimal encoding/decoding.

## Modules

| Module | Public Declarations | Description |
| :--- | :--- | :--- |
| [`Base64`](Base64.md) | `Base64` | Standard RFC 4648 Base64 encoding and strict padded decoding for bytes and UTF-8 strings. |
| [`Hash`](Hash.md) | `Hash` | SHA-256, SHA-1, and MD5 digests (raw bytes and lowercase hex) plus `constant_time_equals`. |
| [`Hex`](Hex.md) | `Hex` | Lowercase hexadecimal encoding and case-insensitive strict decoding. |

> [!WARNING]
> For security-sensitive hashing or integrity checks, use `Hash::sha256` / `Hash::sha256_hex`. `SHA-1` and `MD5` are provided only for legacy interoperability and non-security checksums.

> [!NOTE]
> All modules in `solix.crypto` are stateless, synchronous, and thread-safe. Passing `null` inputs to encoders or hashers returns empty strings or empty byte arrays rather than throwing.
