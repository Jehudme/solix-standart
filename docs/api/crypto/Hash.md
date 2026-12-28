# `Hash`

> [!NOTE]
> Package: `solix.crypto` · Source: `src/crypto/Hash.slx`

## Overview

`Hash` provides one-shot message digest functions for SHA-256 (FIPS 180-4), SHA-1 (RFC 3174), and MD5 (RFC 1321), along with `constant_time_equals` for comparing byte arrays without data-dependent early exit on differing contents.

- **Blocking vs. non-blocking:** Synchronous CPU-bound computation on the calling thread.
- **Thread safety:** Fully thread-safe; stateless utility class.
- **Lifecycle / cleanup:** Static methods only; no resources to manage.
- **Output formats:**
  - Raw byte methods (`sha256`, `sha1`, `md5`) return `32`, `20`, and `16` bytes respectively.
  - Hex methods (`sha256_hex`, `sha1_hex`, `md5_hex`) hash the UTF-8 bytes of the input string and return lowercase hexadecimal strings of `64`, `40`, and `32` characters respectively.
- **Null behavior:** Passing `null` returns `new int8[0]` for raw-byte methods and `""` for hex methods.

> [!WARNING]
> **SHA-1 and MD5 are cryptographically broken** for collision resistance and must not be used for digital signatures, certificate verification, password hashing, or tamper-evident security checks. Use `sha256` / `sha256_hex` for integrity checks, and note that none of these functions are password KDFs (they are fast and unsalted).

> [!NOTE]
> `constant_time_equals` avoids short-circuiting while comparing byte values of equal-length arrays, but returns `false` immediately when array lengths differ.

## Class `Hash`

```solix
public class Hash
```

### Public Methods

#### `sha256`

```solix
public static int8[] sha256(int8[] input_bytes)
```

Computes the SHA-256 digest of a raw byte array.

- **Parameters:**
  - `input_bytes` — Bytes to hash. May be `null` or empty.
- **Returns:** 32-byte `int8[]` digest, or `new int8[0]` if `input_bytes` is `null`.

#### `sha256_hex` (boxed `String`)

```solix
public static String sha256_hex(String input_text)
```

Computes the SHA-256 digest of a boxed `String`'s UTF-8 bytes and formats it as lowercase hex.

- **Parameters:**
  - `input_text` — Input text to hash. May be `null` or have `input_text.data == null`.
- **Returns:** 64-character lowercase hex `String`, or `""` if `input_text` or `input_text.data` is `null`.

#### `sha256_hex` (primitive `string`)

```solix
public static String sha256_hex(string input_text)
```

Wraps a primitive `string` in `solix.core.String` and delegates to `sha256_hex(String)`.

- **Parameters:**
  - `input_text` — Input text to hash. May be `null`.
- **Returns:** 64-character lowercase hex `String`, or `""` if `input_text` is `null`.

#### `sha1`

```solix
public static int8[] sha1(int8[] input_bytes)
```

Computes the SHA-1 digest of a raw byte array (legacy / non-security use only).

- **Parameters:**
  - `input_bytes` — Bytes to hash. May be `null` or empty.
- **Returns:** 20-byte `int8[]` digest, or `new int8[0]` if `input_bytes` is `null`.

#### `sha1_hex` (boxed `String`)

```solix
public static String sha1_hex(String input_text)
```

Computes the SHA-1 digest of a boxed `String`'s UTF-8 bytes as lowercase hex (legacy / non-security use only).

- **Parameters:**
  - `input_text` — Input text to hash. May be `null` or have `input_text.data == null`.
- **Returns:** 40-character lowercase hex `String`, or `""` if `input_text` or `input_text.data` is `null`.

#### `sha1_hex` (primitive `string`)

```solix
public static String sha1_hex(string input_text)
```

Wraps a primitive `string` in `solix.core.String` and delegates to `sha1_hex(String)`.

- **Parameters:**
  - `input_text` — Input text to hash. May be `null`.
- **Returns:** 40-character lowercase hex `String`, or `""` if `input_text` is `null`.

#### `md5`

```solix
public static int8[] md5(int8[] input_bytes)
```

Computes the MD5 digest of a raw byte array (legacy checksums only).

- **Parameters:**
  - `input_bytes` — Bytes to hash. May be `null` or empty.
- **Returns:** 16-byte `int8[]` digest, or `new int8[0]` if `input_bytes` is `null`.

#### `md5_hex` (boxed `String`)

```solix
public static String md5_hex(String input_text)
```

Computes the MD5 digest of a boxed `String`'s UTF-8 bytes as lowercase hex (legacy checksums only).

- **Parameters:**
  - `input_text` — Input text to hash. May be `null` or have `input_text.data == null`.
- **Returns:** 32-character lowercase hex `String`, or `""` if `input_text` or `input_text.data` is `null`.

#### `md5_hex` (primitive `string`)

```solix
public static String md5_hex(string input_text)
```

Wraps a primitive `string` in `solix.core.String` and delegates to `md5_hex(String)`.

- **Parameters:**
  - `input_text` — Input text to hash. May be `null`.
- **Returns:** 32-character lowercase hex `String`, or `""` if `input_text` is `null`.

#### `constant_time_equals`

```solix
public static bool constant_time_equals(int8[] first_bytes, int8[] second_bytes)
```

Compares two byte arrays for equality by XOR-accumulating every byte pair across the full array length so that differing byte positions do not trigger an early return.

- **Parameters:**
  - `first_bytes` — First byte buffer (typically a digest or MAC). May be `null`.
  - `second_bytes` — Second byte buffer to compare against. May be `null`.
- **Returns:** `true` if both are `null` or have identical length and contents; `false` if only one is `null`, lengths differ, or any byte differs.

> [!TIP]
> Always use `Hash::constant_time_equals` when comparing two computed digests or authentication tokens instead of element-by-element loops that break on the first mismatch.

## Example

```solix
import solix.core.String;
import solix.crypto.Hash;

String digest = Hash::sha256_hex("hello");
// "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"

int8[] raw_a = Hash::sha256(new String("secret").to_utf8_bytes());
int8[] raw_b = Hash::sha256(new String("secret").to_utf8_bytes());
bool matches = Hash::constant_time_equals(raw_a, raw_b); // true
```
