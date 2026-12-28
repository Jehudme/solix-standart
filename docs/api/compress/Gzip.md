# `Gzip`

> [!NOTE]
> Package: `solix.compress` · Source: `src/compress/Gzip.slx`

## Class `CompressionException`

```solix
public class CompressionException extends Exception
```

### Public Methods & Constructors

```solix
public CompressionException();
public CompressionException(string message);
public CompressionException(String message);
```

## Class `Gzip`

```solix
public class Gzip
```

### Public Methods & Constructors

```solix
public static int8[] compress(int8[] uncompressed_data);
public static int8[] decompress(int8[] compressed_data);
public static int8[] compress_string(string text);
public static int8[] compress_string(String text);
public static String decompress_to_string(int8[] compressed_data);
```
