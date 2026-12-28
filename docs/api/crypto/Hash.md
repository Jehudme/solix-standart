# `Hash`

> [!NOTE]
> Package: `solix.crypto` · Source: `src/crypto/Hash.slx`

## Class `Hash`

```solix
public class Hash
```

### Public Methods & Constructors

```solix
public static int8[] sha256(int8[] input_bytes);
public static String sha256_hex(String input_text);
public static String sha256_hex(string input_text);
public static int8[] sha1(int8[] input_bytes);
public static String sha1_hex(String input_text);
public static String sha1_hex(string input_text);
public static int8[] md5(int8[] input_bytes);
public static String md5_hex(String input_text);
public static String md5_hex(string input_text);
public static bool constant_time_equals(int8[] first_bytes, int8[] second_bytes);
```
