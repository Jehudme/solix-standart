# `Base64`

> [!NOTE]
> Package: `solix.crypto` · Source: `src/crypto/Base64.slx`

## Overview

`Base64` implements standard RFC 4648 Base64 encoding and decoding using the alphabet `A–Z`, `a–z`, `0–9`, `+`, `/` with `=` padding. It does **not** use the URL-safe (`-_`) alphabet.

- **Blocking vs. non-blocking:** Synchronous CPU-bound operations executed on the calling thread.
- **Thread safety:** Fully thread-safe; stateless utility class.
- **Lifecycle / cleanup:** Static methods only; no resources to close.
- **Padding and whitespace behavior (verified in native bridge):**
  - `encode` / `encode_string` always emit `=` padding to a multiple of 4 characters with no line wrapping.
  - `decode` / `decode_to_string` trim leading/trailing whitespace and ignore interior whitespace characters.
  - `=` padding is strictly validated: padding may only appear at the end, and the number of `=` characters must match the trailing character count (`2` data chars require `==`, `3` data chars require `=`, and a single trailing data char is rejected). Unpadded valid lengths (2 or 3 trailing chars with zero `=` characters) are accepted.
  - Invalid characters, bad padding, or invalid UTF-8 (in `decode_to_string`) cause a `FormatException` to be thrown.

> [!NOTE]
> All `Base64` methods return `""` (empty `String`) or `new int8[0]` when passed `null` instead of throwing.

> [!WARNING]
> URL-safe Base64 strings containing `-` or `_` are rejected by `decode` and `decode_to_string` with `FormatException`. Convert `-`/`_` to `+`/`/` before decoding if interacting with JWTs or URL-safe payloads.

## Class `Base64`

```solix
public class Base64
```

### Public Methods

#### `encode`

```solix
public static String encode(int8[] byte_data)
```

Encodes a raw byte array into standard Base64 with `=` padding.

- **Parameters:**
  - `byte_data` — Raw bytes to encode. May be `null` or empty.
- **Returns:** Boxed `String` containing the Base64 representation, or `""` if `byte_data` is `null` or the native call returns `null`.

#### `encode_string` (boxed `String`)

```solix
public static String encode_string(String input_text)
```

Encodes the UTF-8 bytes of a boxed `solix.core.String` into standard Base64.

- **Parameters:**
  - `input_text` — Text to encode. May be `null` or have `input_text.data == null`.
- **Returns:** Base64-encoded `String`, or `""` if `input_text` or `input_text.data` is `null`.

#### `encode_string` (primitive `string`)

```solix
public static String encode_string(string input_text)
```

Wraps a primitive `string` in `solix.core.String` and delegates to `encode_string(String)`.

- **Parameters:**
  - `input_text` — Text to encode. May be `null`.
- **Returns:** Base64-encoded `String`, or `""` if `input_text` is `null`.

#### `decode` (boxed `String`)

```solix
public static int8[] decode(String base64_text)
```

Decodes a standard Base64 string into raw bytes.

- **Parameters:**
  - `base64_text` — Base64-encoded input. Leading, trailing, and interior whitespace are ignored. May be `null`.
- **Returns:** Decoded `int8[]`, or `new int8[0]` if `base64_text` or `base64_text.data` is `null`.
- **Throws:** `FormatException` (`"Invalid Base64 sequence: ..."`) if the input contains invalid characters, misplaced or incorrect `=` padding, or a dangling single Base64 character.

#### `decode` (primitive `string`)

```solix
public static int8[] decode(string base64_text)
```

Wraps a primitive `string` in `solix.core.String` and delegates to `decode(String)`.

- **Parameters:**
  - `base64_text` — Base64-encoded input. May be `null`.
- **Returns:** Decoded `int8[]`, or `new int8[0]` if `base64_text` is `null`.
- **Throws:** `FormatException` on invalid Base64 input.

#### `decode_to_string` (boxed `String`)

```solix
public static String decode_to_string(String base64_text)
```

Decodes a standard Base64 string and validates the resulting bytes as UTF-8.

- **Parameters:**
  - `base64_text` — Base64-encoded UTF-8 text. May be `null`.
- **Returns:** Decoded boxed `String`, or `""` if `base64_text` or `base64_text.data` is `null`.
- **Throws:** `FormatException` (`"Invalid Base64 sequence: ..."`) if the Base64 sequence is invalid **or** if the decoded bytes are not valid UTF-8.

#### `decode_to_string` (primitive `string`)

```solix
public static String decode_to_string(string base64_text)
```

Wraps a primitive `string` in `solix.core.String` and delegates to `decode_to_string(String)`.

- **Parameters:**
  - `base64_text` — Base64-encoded UTF-8 text. May be `null`.
- **Returns:** Decoded boxed `String`, or `""` if `base64_text` is `null`.
- **Throws:** `FormatException` on invalid Base64 or invalid UTF-8 byte sequences.

## Example

```solix
import solix.core.FormatException;
import solix.core.String;
import solix.crypto.Base64;

String encoded = Base64::encode_string("Hello World"); // "SGVsbG8gV29ybGQ="
String decoded = Base64::decode_to_string(encoded);     // "Hello World"

int8[] raw = Base64::decode("QUJD");                    // [65, 66, 67]

try {
    Base64::decode("!!!");
} catch (FormatException err) {
    // invalid Base64 input
}
```
