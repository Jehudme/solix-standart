# `Hex`

> [!NOTE]
> Package: `solix.crypto` · Source: `src/crypto/Hex.slx`

## Overview

`Hex` converts between raw byte arrays (`int8[]`) and hexadecimal strings.

- **Blocking vs. non-blocking:** Synchronous CPU-bound conversion on the calling thread.
- **Thread safety:** Fully thread-safe; stateless utility class.
- **Lifecycle / cleanup:** Static methods only; no resources to manage.
- **Formatting and validation rules (verified in native bridge):**
  - `encode` always outputs lowercase hexadecimal (`0–9`, `a–f`) with two characters per byte and no prefix or separators.
  - `decode` trims leading and trailing whitespace, accepts both lowercase and uppercase ASCII hex digits (`0–9`, `a–f`, `A–F`), and requires an even number of hex characters.
  - `decode` does **not** strip `0x` prefixes, colons, spaces, or internal whitespace; any such character or odd length throws `FormatException`.
  - Passing `null` returns `""` for `encode` and `new int8[0]` for `decode`.

> [!NOTE]
> Passing an empty string or whitespace-only string to `Hex::decode` returns an empty `int8[0]` (length `0` is even).

## Class `Hex`

```solix
public class Hex
```

### Public Methods

#### `encode`

```solix
public static String encode(int8[] byte_data)
```

Encodes a raw byte array as a lowercase hexadecimal string with no prefix or delimiter.

- **Parameters:**
  - `byte_data` — Raw bytes to encode. May be `null` or empty.
- **Returns:** Boxed `String` of length `2 * byte_data.length`, or `""` if `byte_data` is `null` or the native call returns `null`.

#### `decode` (boxed `String`)

```solix
public static int8[] decode(String hex_string)
```

Decodes an even-length hexadecimal string into a raw byte array.

- **Parameters:**
  - `hex_string` — Hexadecimal string (case-insensitive; outer whitespace trimmed). May be `null`.
- **Returns:** Decoded `int8[]`, or `new int8[0]` if `hex_string` or `hex_string.data` is `null`.
- **Throws:** `FormatException` (`"Invalid hexadecimal string format: ..."`) if the trimmed length is odd or any character is not in `[0-9a-fA-F]`.

#### `decode` (primitive `string`)

```solix
public static int8[] decode(string hex_string)
```

Wraps a primitive `string` in `solix.core.String` and delegates to `decode(String)`.

- **Parameters:**
  - `hex_string` — Hexadecimal string. May be `null`.
- **Returns:** Decoded `int8[]`, or `new int8[0]` if `hex_string` is `null`.
- **Throws:** `FormatException` on odd length or non-hex characters.

## Example

```solix
import solix.core.FormatException;
import solix.core.String;
import solix.crypto.Hex;

int8[] sample = new int8[4];
sample[0] = (int8)0xCA;
sample[1] = (int8)0xFE;
sample[2] = (int8)0xBA;
sample[3] = (int8)0xBE;

String encoded = Hex::encode(sample);    // "cafebabe"
int8[] decoded = Hex::decode("CAFEBABE");

try {
    Hex::decode("zz");
} catch (FormatException err) {
    // invalid hex digits
}
```
