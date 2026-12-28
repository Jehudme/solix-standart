# `Exceptions`

> [!NOTE]
> Package: `solix.core` · Source: `src/core/Exceptions.slx`

## Class `IllegalArgumentException`

```solix
public class IllegalArgumentException extends RuntimeException
```

### Fields

```solix
public string parameter_name;
```

### Public Methods & Constructors

```solix
public IllegalArgumentException();
public IllegalArgumentException(string message);
public IllegalArgumentException(String message);
public IllegalArgumentException(string parameter_name, string message);
public IllegalArgumentException(String parameter_name, String message);
public IllegalArgumentException(string message, Exception cause);
public IllegalArgumentException(String message, Exception cause);
```

## Class `ArgumentNullException`

```solix
public class ArgumentNullException extends IllegalArgumentException
```

### Public Methods & Constructors

```solix
public ArgumentNullException();
public ArgumentNullException(string parameter_name);
public ArgumentNullException(string parameter_name, string message);
public ArgumentNullException(String parameter_name, String message);
```

## Class `ArgumentOutOfRangeException`

```solix
public class ArgumentOutOfRangeException extends IllegalArgumentException
```

### Public Methods & Constructors

```solix
public ArgumentOutOfRangeException();
public ArgumentOutOfRangeException(string parameter_name);
public ArgumentOutOfRangeException(string parameter_name, string message);
public ArgumentOutOfRangeException(String parameter_name, String message);
```

## Class `InvalidOperationException`

```solix
public class InvalidOperationException extends RuntimeException
```

### Public Methods & Constructors

```solix
public InvalidOperationException();
public InvalidOperationException(string message);
public InvalidOperationException(String message);
public InvalidOperationException(string message, Exception cause);
public InvalidOperationException(String message, Exception cause);
```

## Class `FormatException`

```solix
public class FormatException extends RuntimeException
```

### Public Methods & Constructors

```solix
public FormatException();
public FormatException(string message);
public FormatException(String message);
public FormatException(string message, Exception cause);
public FormatException(String message, Exception cause);
```

## Class `NumberFormatException`

```solix
public class NumberFormatException extends IllegalArgumentException
```

### Public Methods & Constructors

```solix
public NumberFormatException();
public NumberFormatException(string message);
public NumberFormatException(String message);
public NumberFormatException(string message, Exception cause);
public NumberFormatException(String message, Exception cause);
```

## Class `IOException`

```solix
public class IOException extends Exception
```

### Public Methods & Constructors

```solix
public IOException();
public IOException(string message);
public IOException(String message);
public IOException(string message, Exception cause);
public IOException(String message, Exception cause);
```

## Class `FileNotFoundException`

```solix
public class FileNotFoundException extends IOException
```

### Fields

```solix
public String target_path;
```

### Public Methods & Constructors

```solix
public FileNotFoundException();
public FileNotFoundException(string message);
public FileNotFoundException(String message);
public FileNotFoundException(string target_path, string message);
public FileNotFoundException(String target_path, String message);
public FileNotFoundException(char[] target_path, string message);
```

## Class `EndOfStreamException`

```solix
public class EndOfStreamException extends IOException
```

### Public Methods & Constructors

```solix
public EndOfStreamException();
public EndOfStreamException(string message);
public EndOfStreamException(String message);
public EndOfStreamException(string message, Exception cause);
public EndOfStreamException(String message, Exception cause);
```

## Class `DirectoryNotFoundException`

```solix
public class DirectoryNotFoundException extends IOException
```

### Fields

```solix
public String target_path;
```

### Public Methods & Constructors

```solix
public DirectoryNotFoundException();
public DirectoryNotFoundException(string message);
public DirectoryNotFoundException(String message);
public DirectoryNotFoundException(string target_path, string message);
public DirectoryNotFoundException(String target_path, String message);
public DirectoryNotFoundException(char[] target_path, string message);
public DirectoryNotFoundException(string message, Exception cause);
public DirectoryNotFoundException(String message, Exception cause);
```

## Class `TimeoutException`

```solix
public class TimeoutException extends Exception
```

### Public Methods & Constructors

```solix
public TimeoutException();
public TimeoutException(string message);
public TimeoutException(String message);
public TimeoutException(string message, Exception cause);
public TimeoutException(String message, Exception cause);
```

## Class `KeyNotFoundException`

```solix
public class KeyNotFoundException extends RuntimeException
```

### Public Methods & Constructors

```solix
public KeyNotFoundException();
public KeyNotFoundException(string message);
public KeyNotFoundException(String message);
public KeyNotFoundException(string message, Exception cause);
public KeyNotFoundException(String message, Exception cause);
```

## Class `UnsupportedOperationException`

```solix
public class UnsupportedOperationException extends RuntimeException
```

### Public Methods & Constructors

```solix
public UnsupportedOperationException();
public UnsupportedOperationException(string message);
public UnsupportedOperationException(String message);
public UnsupportedOperationException(string message, Exception cause);
public UnsupportedOperationException(String message, Exception cause);
```

## Class `NoSuchElementException`

```solix
public class NoSuchElementException extends RuntimeException
```

### Public Methods & Constructors

```solix
public NoSuchElementException();
public NoSuchElementException(string message);
public NoSuchElementException(String message);
public NoSuchElementException(string message, Exception cause);
public NoSuchElementException(String message, Exception cause);
```

## Class `SecurityException`

```solix
public class SecurityException extends Exception
```

### Public Methods & Constructors

```solix
public SecurityException();
public SecurityException(string message);
public SecurityException(String message);
public SecurityException(string message, Exception cause);
public SecurityException(String message, Exception cause);
```

## Class `CryptoException`

```solix
public class CryptoException extends Exception
```

### Public Methods & Constructors

```solix
public CryptoException();
public CryptoException(string message);
public CryptoException(String message);
public CryptoException(string message, Exception cause);
public CryptoException(String message, Exception cause);
```

## Class `ProcessException`

```solix
public class ProcessException extends Exception
```

### Fields

```solix
public int32 process_exit_code;
```

### Public Methods & Constructors

```solix
public ProcessException();
public ProcessException(string message);
public ProcessException(String message);
public ProcessException(string message, int32 process_exit_code);
public ProcessException(String message, int32 process_exit_code);
```
